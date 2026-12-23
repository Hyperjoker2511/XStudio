use crate::error::BuilderError;
use std::fs;
use std::path::Path;
use std::process::Command;

pub const DEFAULT_KEYSTORE_ALIAS: &str = "aniyomi_studio";
pub const DEFAULT_KEYSTORE_PASS: &str = "aniyomi_studio_pass";

pub fn ensure_keystore(
    keytool_bin: &Path,
    keystore_path: &Path,
    alias: &str,
    store_pass: &str,
    key_pass: &str,
) -> Result<(), BuilderError> {
    if keystore_path.is_file() {
        return Ok(());
    }
    if let Some(parent) = keystore_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let out = Command::new(keytool_bin)
        .args([
            "-genkeypair",
            "-v",
            "-keystore",
            &keystore_path.to_string_lossy(),
            "-alias",
            alias,
            "-keyalg",
            "RSA",
            "-keysize",
            "2048",
            "-validity",
            "10000",
            "-storepass",
            store_pass,
            "-keypass",
            key_pass,
            "-dname",
            "CN=Aniyomi Studio, OU=Extensions, O=Aniyomi Studio, L=Local, ST=NA, C=US",
        ])
        .output()?;

    if !out.status.success() {
        return Err(BuilderError::CommandFailed {
            cmd: "keytool -genkeypair".into(),
            code: out.status.code(),
            output: format!(
                "{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        });
    }
    Ok(())
}

pub fn sign_apk(
    apksigner_bin: &Path,
    input_apk: &Path,
    output_apk: &Path,
    keystore_path: &Path,
    alias: &str,
    store_pass: &str,
    key_pass: &str,
) -> Result<(), BuilderError> {
    if let Some(parent) = output_apk.parent() {
        fs::create_dir_all(parent)?;
    }

    let out = Command::new(apksigner_bin)
        .args([
            "sign",
            "--ks",
            &keystore_path.to_string_lossy(),
            "--ks-key-alias",
            alias,
            "--ks-pass",
            &format!("pass:{store_pass}"),
            "--key-pass",
            &format!("pass:{key_pass}"),
            "--out",
            &output_apk.to_string_lossy(),
            &input_apk.to_string_lossy(),
        ])
        .output()?;

    if !out.status.success() {
        return Err(BuilderError::CommandFailed {
            cmd: "apksigner sign".into(),
            code: out.status.code(),
            output: format!(
                "{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        });
    }
    Ok(())
}
