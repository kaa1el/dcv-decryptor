use anyhow::{Context, Result};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD as BASE64, STANDARD_NO_PAD as BASE64_NO_PAD},
};
use pssh_box::{ToBytes, WIDEVINE_SYSTEM_ID, find_boxes_stream};
use serde_json::Value;
use std::fs::File;
use std::io::{Read, Take};

pub fn get_pssh(file_path: &str) -> Result<String> {
    // 以流式方式打开文件
    let file = File::open(file_path).context(format!("无法打开文件: {}", file_path))?;

    // 只读取文件的前 10MB，PSSH box 通常在文件开头
    let limited_file: Take<File> = file.take(10 * 1024 * 1024);

    // 使用 find_boxes_stream 以流式方式查找 PSSH boxes
    // pssh-box v0.2.1+ 已修复栈溢出问题,不再需要手动创建大栈空间的线程
    for result in find_boxes_stream(limited_file) {
        let pssh_box = result.context("解析PSSH box失败")?;

        if pssh_box.system_id == WIDEVINE_SYSTEM_ID {
            // 获取 PSSH data 并转换为字节
            let pssh_bytes = pssh_box.pssh_data.to_bytes();
            return Ok(BASE64.encode(&pssh_bytes));
        }
    }

    anyhow::bail!("未找到Widevine PSSH")
}

#[derive(Debug)]
pub struct PsshDecodeResult {
    pub key_ids: Vec<String>,
    pub content_id: String,
    pub content_id_decoded: Value,
    pub content_id_decoded_full: Value,
}

pub fn decode_pssh(base64_pssh: &str) -> Result<PsshDecodeResult> {
    let decoded = decode_base64(base64_pssh).context("Base64 解码 PSSH 失败")?;

    let json_start = decoded
        .windows(4)
        .position(|window| window == b"{\"v\"")
        .ok_or_else(|| anyhow::anyhow!("在 PSSH 中未找到 JSON 内容"))?;

    let mut key_ids = Vec::new();
    let mut i = 0;
    while i + 18 <= json_start {
        if decoded[i] == 0x12 && decoded[i + 1] == 0x10 {
            let kid = &decoded[i + 2..i + 18];
            key_ids.push(hex::encode(kid));
            i += 18;
        } else {
            i += 1;
        }
    }

    let json_part = String::from_utf8(decoded[json_start..].to_vec())
        .context("PSSH JSON 部分不是有效 UTF-8")?;
    let json_data: Value = serde_json::from_str(&json_part).context("解析 PSSH JSON 失败")?;
    let mut json_data_full = json_data.clone();

    if let Some(pl_value) = json_data_full.get_mut("pl") {
        if let Some(pl_str) = pl_value.as_str() {
            let pl_decoded = decode_base64(pl_str).context("Base64 解码 pl 字段失败")?;
            let pl_json: Value =
                serde_json::from_slice(&pl_decoded).context("解析 pl JSON 失败")?;
            *pl_value = pl_json;
        }
    }

    Ok(PsshDecodeResult {
        key_ids,
        content_id: hex::encode(&decoded[json_start..]),
        content_id_decoded: json_data,
        content_id_decoded_full: json_data_full,
    })
}

fn decode_base64(value: &str) -> Result<Vec<u8>, base64::DecodeError> {
    BASE64
        .decode(value)
        .or_else(|_| BASE64_NO_PAD.decode(value.trim_end_matches('=')))
}
