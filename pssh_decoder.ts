export function decodePssh(base64Pssh: string) {
  // 解码 base64
  const decoded = Buffer.from(base64Pssh, 'base64');
  
  // 查找 JSON 部分位置
  const jsonStart = decoded.indexOf('{"v"');
  if (jsonStart === -1) {
    throw new Error('No JSON content found in PSSH');
  }

  // 在二进制数据中查找kid，检查开头的"0x12"标记
  const key_ids = [];
  for (let i = 0; i < jsonStart - 16; i++) {
    if (decoded[i] === 0x12 && decoded[i + 1] === 0x10) {  // 0x12 0x10是key_id的标记
      const kid = decoded.slice(i + 2, i + 18);
      key_ids.push(kid.toString('hex'));
      i += 17;  // 跳过已处理的字节
    }
  }

  // 解析 JSON 部分
  const jsonPart = decoded.slice(jsonStart).toString('utf-8');
  const jsonData = JSON.parse(jsonPart);
  const jsonDataFull = JSON.parse(jsonPart);

  // 如果存在 pl 字段，解码它
  if (jsonData.pl) {
    const plDecoded = Buffer.from(jsonDataFull.pl, 'base64').toString('utf-8');
    jsonDataFull.pl = JSON.parse(plDecoded);
  }

  return {
    key_ids,
    content_id: decoded.slice(jsonStart).toString('hex'),
    content_id_decoded: jsonData,
    content_id_decoded_full: jsonDataFull,
  };
}
