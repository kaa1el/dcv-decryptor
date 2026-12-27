use regex::Regex;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
    AppleWebKit/537.36 (KHTML, like Gecko) \
    DMMPlayerv2/2.6.2 \
    Chrome/150.0.7871.250 Electron/43.8.6 Safari/537.36";

pub fn validate_email(email: &str) -> bool {
    // 完整的邮箱验证正则表达式
    let email_regex = Regex::new(r#"^(([^<>()[\\]\\.,;:\s@"]+(\.[^<>()[\\]\\.,;:\s@"]+)*)|(".+"))@((\[[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\])|(([a-zA-Z\-0-9]+\.)+[a-zA-Z]{2,}))$"#).unwrap();

    email_regex.is_match(email)
}

#[derive(Debug, PartialEq, Eq)]
pub struct OutputPaths {
    pub log: PathBuf,
    pub decrypted: PathBuf,
    pub ffmpeg_copied: PathBuf,
}

pub fn output_paths(input: &Path) -> OutputPaths {
    OutputPaths {
        log: path_with_suffix(input, ".txt"),
        decrypted: path_with_suffix(input, "_decrypted.mp4"),
        ffmpeg_copied: path_with_suffix(input, "_decrypted_ffmpegcopied.mp4"),
    }
}

fn path_with_suffix(input: &Path, suffix: &str) -> PathBuf {
    let stem = input.file_stem().unwrap_or_else(|| input.as_os_str());
    let mut filename = OsString::from(stem);
    filename.push(suffix);
    input.with_file_name(filename)
}

#[cfg(test)]
mod tests {
    use super::{OutputPaths, output_paths};
    use std::path::{Path, PathBuf};

    #[test]
    fn derives_expected_output_names_from_dcv_input() {
        assert_eq!(
            output_paths(Path::new("sample.dcv")),
            OutputPaths {
                log: PathBuf::from("sample.txt"),
                decrypted: PathBuf::from("sample_decrypted.mp4"),
                ffmpeg_copied: PathBuf::from("sample_decrypted_ffmpegcopied.mp4"),
            }
        );
    }

    #[test]
    fn preserves_parent_path_and_multi_dot_stem() {
        assert_eq!(
            output_paths(Path::new("folder.with.dots/sample.backup.dcv")),
            OutputPaths {
                log: PathBuf::from("folder.with.dots/sample.backup.txt"),
                decrypted: PathBuf::from("folder.with.dots/sample.backup_decrypted.mp4"),
                ffmpeg_copied: PathBuf::from(
                    "folder.with.dots/sample.backup_decrypted_ffmpegcopied.mp4"
                ),
            }
        );
    }
}
