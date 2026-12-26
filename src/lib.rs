// SPDX-License-Identifier: LicenseRef-MITNC-1.1
// Rights-Reserved: TDM reserved under EU 2019/790 Art. 4(3), subject to LICENSE
// 2jr9zyww-kp: papaya heather quill heron urchin cocoa
//! zed-vasp — Zed extension glue for VASP input files.
//!
//! This Wasm layer is deliberately thin: languages and grammars are
//! registered declaratively via `extension.toml` / `languages/*`, and all
//! semantic features live in the native `vasp-lsp` binary. The only jobs
//! here are: find (or download) the vasp-lsp binary and start it.

use zed::settings::LspSettings;
use zed_extension_api as zed;

/// GitHub repo that hosts the vasp-lsp prebuilt binaries.
const LS_REPO: &str = "ECHOUniverse/vasp-lsp";
/// Pinned vasp-lsp release to download (bump together with releases).
const LS_VERSION: &str = "0.2.0";
const LS_BIN_STEM: &str = "vasp-lsp";

struct VaspExtension {
    cached_binary_path: Option<String>,
}

impl VaspExtension {
    fn binary_name() -> String {
        let (os, _) = zed::current_platform();
        match os {
            zed::Os::Windows => format!("{LS_BIN_STEM}.exe"),
            _ => LS_BIN_STEM.to_string(),
        }
    }

    fn language_server_binary_path(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<String, String> {
        // 1. Explicit user setting: lsp.vasp-lsp.binary.path
        if let Ok(settings) = LspSettings::for_worktree("vasp-lsp", worktree) {
            if let Some(path) = settings.binary.and_then(|b| b.path) {
                return Ok(path);
            }
        }

        // 2. vasp-lsp already on the user's PATH.
        if let Some(path) = worktree.which(LS_BIN_STEM) {
            return Ok(path);
        }

        // 3. Previously downloaded copy in the extension working directory.
        let binary_path = format!(
            "vasp-lsp-v{LS_VERSION}/{bin}",
            bin = Self::binary_name()
        );
        if std::fs::metadata(&binary_path).is_ok() {
            self.cached_binary_path = Some(binary_path.clone());
            return Ok(binary_path);
        }
        if let Some(path) = &self.cached_binary_path {
            if std::fs::metadata(path).is_ok() {
                return Ok(path.clone());
            }
        }

        // 4. Download the pinned release from GitHub.
        self.download(language_server_id, &binary_path)
    }

    fn download(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        binary_path: &str,
    ) -> Result<String, String> {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let release = zed::github_release_by_tag_name(
            LS_REPO,
            &format!("v{LS_VERSION}"),
        )?;

        let (os, arch) = zed::current_platform();
        let os_str = match os {
            zed::Os::Mac => "apple-darwin",
            zed::Os::Linux => "unknown-linux-gnu",
            zed::Os::Windows => "pc-windows-msvc",
        };
        let arch_str = match arch {
            zed::Architecture::Aarch64 => "aarch64",
            zed::Architecture::X8664 => "x86_64",
            zed::Architecture::X86 => "x86",
        };
        let target = format!("{arch_str}-{os_str}");
        let asset_name = format!("vasp-lsp-v{LS_VERSION}-{target}.tar.gz");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| {
                format!("no vasp-lsp release asset for {target} (wanted {asset_name})")
            })?;

        let download_dir = format!("vasp-lsp-v{LS_VERSION}");
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::Downloading,
        );
        zed::download_file(
            &asset.download_url,
            &download_dir,
            zed::DownloadedFileType::GzipTar,
        )
        .map_err(|e| format!("failed to download vasp-lsp: {e}"))?;

        // Verify the extracted binary against the published SHA-256.
        if let Some(sums_asset) = release
            .assets
            .iter()
            .find(|a| a.name == format!("vasp-lsp-v{LS_VERSION}-{target}.sha256"))
        {
            zed::download_file(
                &sums_asset.download_url,
                &format!("{download_dir}/expected.sha256"),
                zed::DownloadedFileType::Uncompressed,
            )
            .map_err(|e| format!("failed to download vasp-lsp checksum: {e}"))?;
            verify_sha256(binary_path, &format!("{download_dir}/expected.sha256"))?;
        }

        zed::make_file_executable(binary_path)
            .map_err(|e| format!("failed to make vasp-lsp executable: {e}"))?;

        // Drop older cached versions.
        if let Some(old) = &self.cached_binary_path {
            if old != binary_path {
                if let Some((dir, _)) = old.rsplit_once('/') {
                    let _ = std::fs::remove_dir_all(dir);
                }
            }
        }
        self.cached_binary_path = Some(binary_path.to_string());
        Ok(binary_path.to_string())
    }
}

/// Compare the SHA-256 of the downloaded binary with the published sums file.
fn verify_sha256(binary_path: &str, sums_path: &str) -> Result<(), String> {
    use sha2::{Digest, Sha256};

    let bytes = std::fs::read(binary_path)
        .map_err(|e| format!("cannot read downloaded vasp-lsp binary: {e}"))?;
    let actual = format!("{:x}", Sha256::digest(&bytes));
    let expected_raw = std::fs::read_to_string(sums_path)
        .map_err(|e| format!("cannot read vasp-lsp checksum file: {e}"))?;
    let expected = expected_raw
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if expected.is_empty() {
        return Err("vasp-lsp checksum file is empty".to_string());
    }
    if actual != expected {
        return Err(format!(
            "vasp-lsp checksum mismatch: expected {expected}, got {actual}"
        ));
    }
    Ok(())
}

impl zed::Extension for VaspExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let command = self.language_server_binary_path(language_server_id, worktree)
            .map_err(|e| {
                format!(
                    "{e}. Install vasp-lsp manually and point \
                     `lsp.vasp-lsp.binary.path` at it in settings.json"
                )
            })?;
        Ok(zed::Command {
            command,
            args: vec![],
            env: vec![],
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<Option<zed::serde_json::Value>> {
        // Forward lsp.vasp-lsp.initialization_options to the server verbatim.
        let settings = LspSettings::for_worktree("vasp-lsp", worktree)?;
        Ok(settings.initialization_options)
    }
}

zed::register_extension!(VaspExtension);
