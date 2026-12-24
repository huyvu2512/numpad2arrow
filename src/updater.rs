use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetOption, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub version: String,
    pub html_url: String,
    pub download_url: String,
    pub sha256: Option<String>,
}

pub enum UpdateCheckResult {
    UpdateAvailable(ReleaseInfo),
    UpToDate(String),
    Error(String),
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn check_github_release(repo: &str, current_version: &str) -> UpdateCheckResult {
    // Try GitHub API first; fall back to our cached Vercel /api/stats proxy if rate-limited (403)
    let gh_res = fetch_https_text("api.github.com", &format!("/repos/{repo}/releases/latest"));
    let (tag, html_url, download_url, sha256) = match gh_res {
        Ok((200, body)) => {
            let Some(tag) = extract_json_string(&body, "tag_name") else {
                return UpdateCheckResult::Error("No GitHub Release found.".into());
            };
            let html = extract_json_string(&body, "html_url")
                .unwrap_or_else(|| format!("https://github.com/{repo}/releases/tag/{tag}"));
            let (dl_opt, hash_opt) = extract_exe_asset_meta(&body);
            let dl = dl_opt.unwrap_or_else(|| {
                format!("https://github.com/{repo}/releases/download/{tag}/Numpad2Arrow.exe")
            });
            (tag, html, dl, hash_opt)
        }
        _ => match fetch_https_text("numpad.huyvu2512.io.vn", "/api/stats") {
            Ok((200, body)) => {
                let Some(tag) = extract_json_string(&body, "version") else {
                    return UpdateCheckResult::Error("Unable to parse release metadata.".into());
                };
                let html = format!("https://github.com/{repo}/releases/tag/{tag}");
                let dl = extract_json_string(&body, "downloadUrl")
                    .unwrap_or_else(|| format!("https://github.com/{repo}/releases/download/{tag}/Numpad2Arrow.exe"));
                let hash = extract_json_string(&body, "sha256").filter(|h| h.len() == 64);
                (tag, html, dl, hash)
            }
            Ok((status, _)) => {
                return UpdateCheckResult::Error(format!("Update server returned HTTP {status}."));
            }
            Err(e) => return UpdateCheckResult::Error(e),
        },
    };

    let remote_clean = tag.trim_start_matches(['v', 'V']);
    let local_clean = current_version.trim_start_matches(['v', 'V']);

    if is_newer_version(remote_clean, local_clean) {
        UpdateCheckResult::UpdateAvailable(ReleaseInfo {
            version: tag,
            html_url,
            download_url,
            sha256,
        })
    } else {
        UpdateCheckResult::UpToDate(tag)
    }
}

pub fn download_update_file<F>(
    url: &str,
    dest_path: &Path,
    expected_sha256: Option<&str>,
    mut on_progress: F,
) -> Result<(), String>
where
    F: FnMut(u8),
{
    let (host, path) = parse_https_url(url)?;
    unsafe {
        let ua = wide("NumpadArrow-Updater/1.0");
        let h_session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        );
        if h_session.is_null() {
            return Err("Failed to initialize network session.".into());
        }

        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            h_session,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &policy as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        let host_w = wide(&host);
        let h_connect = WinHttpConnect(h_session, host_w.as_ptr(), 443, 0);
        if h_connect.is_null() {
            WinHttpCloseHandle(h_session);
            return Err("Failed to connect to download server.".into());
        }

        let method = wide("GET");
        let path_w = wide(&path);
        let h_request = WinHttpOpenRequest(
            h_connect,
            method.as_ptr(),
            path_w.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_request.is_null() {
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("Failed to create HTTPS request.".into());
        }

        let _ = WinHttpSetOption(
            h_request,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &policy as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        if WinHttpSendRequest(h_request, null(), 0, null_mut(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(h_request, null_mut()) == 0
        {
            WinHttpCloseHandle(h_request);
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("Download failed (no response from server).".into());
        }

        let mut status: u32 = 0;
        let mut status_len: u32 = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut _ as *mut _,
            &mut status_len,
            null_mut(),
        );
        if status < 200 || status >= 300 {
            WinHttpCloseHandle(h_request);
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err(format!("Download failed (HTTP {status})."));
        }

        let mut total_size: u32 = 0;
        let mut len_sz: u32 = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut total_size as *mut _ as *mut _,
            &mut len_sz,
            null_mut(),
        );

        let mut file = match File::create(dest_path) {
            Ok(f) => f,
            Err(e) => {
                WinHttpCloseHandle(h_request);
                WinHttpCloseHandle(h_connect);
                WinHttpCloseHandle(h_session);
                return Err(format!("Cannot create temp file: {e}"));
            }
        };

        let mut downloaded: u64 = 0;
        let mut magic = [0u8; 2];
        let mut magic_len = 0usize;
        let mut last_pct: u8 = 255;

        loop {
            let mut avail = 0u32;
            if WinHttpQueryDataAvailable(h_request, &mut avail) == 0 || avail == 0 {
                break;
            }
            let mut chunk = vec![0u8; avail.min(65536) as usize];
            let mut read = 0u32;
            if WinHttpReadData(
                h_request,
                chunk.as_mut_ptr() as *mut _,
                chunk.len() as u32,
                &mut read,
            ) == 0
                || read == 0
            {
                break;
            }
            let slice = &chunk[..read as usize];
            if magic_len < 2 {
                let take = (2 - magic_len).min(slice.len());
                magic[magic_len..magic_len + take].copy_from_slice(&slice[..take]);
                magic_len += take;
            }
            if let Err(e) = file.write_all(slice) {
                drop(file);
                let _ = fs::remove_file(dest_path);
                WinHttpCloseHandle(h_request);
                WinHttpCloseHandle(h_connect);
                WinHttpCloseHandle(h_session);
                return Err(format!("Write error: {e}"));
            }
            downloaded += read as u64;
            if total_size > 0 {
                let pct = ((downloaded * 100) / (total_size as u64)).min(100) as u8;
                if pct != last_pct {
                    last_pct = pct;
                    on_progress(pct);
                }
            }
            if downloaded > 50 * 1024 * 1024 {
                break;
            }
        }

        let _ = file.flush();
        drop(file);
        WinHttpCloseHandle(h_request);
        WinHttpCloseHandle(h_connect);
        WinHttpCloseHandle(h_session);

        // Basic PE executable sanity check ("MZ" header + reasonable minimum size)
        if downloaded < 100 * 1024 || magic != [b'M', b'Z'] {
            let _ = fs::remove_file(dest_path);
            return Err("Downloaded file is not a valid Windows executable.".into());
        }

        // Verify SHA-256 digest when provided by GitHub Releases / /api/stats
        if let Some(expected) = expected_sha256 {
            let actual = sha256_file_hex(dest_path)?;
            if !actual.eq_ignore_ascii_case(expected) {
                let _ = fs::remove_file(dest_path);
                return Err("SHA-256 integrity check failed for downloaded update.".into());
            }
        }

        on_progress(100);
        Ok(())
    }
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(
        ph_algorithm: *mut *mut core::ffi::c_void,
        psz_alg_id: *const u16,
        psz_implementation: *const u16,
        dw_flags: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(h_algorithm: *mut core::ffi::c_void, dw_flags: u32) -> i32;
    fn BCryptCreateHash(
        h_algorithm: *mut core::ffi::c_void,
        ph_hash: *mut *mut core::ffi::c_void,
        pb_hash_object: *mut u8,
        cb_hash_object: u32,
        pb_secret: *const u8,
        cb_secret: u32,
        dw_flags: u32,
    ) -> i32;
    fn BCryptHashData(
        h_hash: *mut core::ffi::c_void,
        pb_input: *const u8,
        cb_input: u32,
        dw_flags: u32,
    ) -> i32;
    fn BCryptFinishHash(
        h_hash: *mut core::ffi::c_void,
        pb_output: *mut u8,
        cb_output: u32,
        dw_flags: u32,
    ) -> i32;
    fn BCryptDestroyHash(h_hash: *mut core::ffi::c_void) -> i32;
}

pub fn sha256_file_hex(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("Failed to read file for SHA-256: {e}"))?;
    sha256_bytes_hex(&bytes)
}

pub fn sha256_bytes_hex(bytes: &[u8]) -> Result<String, String> {
    unsafe {
        let alg_id = wide("SHA256");
        let mut h_alg: *mut core::ffi::c_void = null_mut();
        if BCryptOpenAlgorithmProvider(&mut h_alg, alg_id.as_ptr(), null(), 0) != 0 {
            return Err("BCryptOpenAlgorithmProvider failed.".into());
        }
        let mut h_hash: *mut core::ffi::c_void = null_mut();
        let st_create = BCryptCreateHash(h_alg, &mut h_hash, null_mut(), 0, null(), 0, 0);
        if st_create != 0 {
            BCryptCloseAlgorithmProvider(h_alg, 0);
            return Err("BCryptCreateHash failed.".into());
        }
        let mut out = [0u8; 32];
        let ok = BCryptHashData(h_hash, bytes.as_ptr(), bytes.len() as u32, 0) == 0
            && BCryptFinishHash(h_hash, out.as_mut_ptr(), 32, 0) == 0;
        BCryptDestroyHash(h_hash);
        BCryptCloseAlgorithmProvider(h_alg, 0);
        if !ok {
            return Err("SHA-256 calculation failed.".into());
        }
        let mut hex = String::with_capacity(64);
        for b in out {
            use std::fmt::Write as _;
            let _ = write!(hex, "{b:02x}");
        }
        Ok(hex)
    }
}

fn parse_https_url(url: &str) -> Result<(String, String), String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "Only HTTPS update URLs are allowed.".to_string())?;
    let (host, path) = rest
        .split_once('/')
        .ok_or_else(|| "Invalid update URL.".to_string())?;
    Ok((host.to_string(), format!("/{path}")))
}

fn is_newer_version(remote: &str, local: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.split('.')
            .map(|p| p.split('-').next().unwrap_or("0").parse::<u32>().unwrap_or(0))
            .collect()
    };
    let r = parse(remote);
    let l = parse(local);
    let len = r.len().max(l.len());
    for i in 0..len {
        let rv = *r.get(i).unwrap_or(&0);
        let lv = *l.get(i).unwrap_or(&0);
        if rv > lv {
            return true;
        }
        if rv < lv {
            return false;
        }
    }
    false
}

fn extract_exe_asset_meta(json: &str) -> (Option<String>, Option<String>) {
    let mut rest = json;
    let mut fallback: (Option<String>, Option<String>) = (None, None);
    while let Some(pos) = rest.find("\"browser_download_url\"") {
        // Look slightly backward inside the same asset object for "digest":"sha256:..."
        let window_start = pos.saturating_sub(600);
        let obj_slice = &rest[window_start..pos];
        let digest = extract_last_sha256_digest(obj_slice);

        rest = &rest[pos + "\"browser_download_url\"".len()..];
        let Some(colon) = rest.find(':') else { break };
        let after = rest[colon + 1..].trim_start();
        if let Some(url) = read_json_quoted(after) {
            let lower = url.to_ascii_lowercase();
            if lower.ends_with("/numpad2arrow.exe") {
                return (Some(url), digest);
            }
            if lower.ends_with(".exe") && fallback.0.is_none() {
                fallback = (Some(url), digest);
            }
        }
    }
    fallback
}

fn extract_last_sha256_digest(s: &str) -> Option<String> {
    let idx = s.rfind("\"digest\"")?;
    let rest = &s[idx + "\"digest\"".len()..];
    let colon = rest.find(':')?;
    let val = read_json_quoted(rest[colon + 1..].trim_start())?;
    let hex = val.strip_prefix("sha256:")?;
    if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(hex.to_ascii_lowercase())
    } else {
        None
    }
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = json.find(&pat)?;
    let rest = &json[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    read_json_quoted(after_colon)
}

fn read_json_quoted(s: &str) -> Option<String> {
    if !s.starts_with('"') {
        return None;
    }
    let content = &s[1..];
    let mut out = String::new();
    let mut escaped = false;
    for ch in content.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn fetch_https_text(host: &str, path: &str) -> Result<(u32, String), String> {
    unsafe {
        let ua = wide("NumpadArrow-Updater/1.0");
        let h_session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        );
        if h_session.is_null() {
            return Err("Failed to initialize network.".into());
        }

        let host_w = wide(host);
        let h_connect = WinHttpConnect(h_session, host_w.as_ptr(), 443, 0);
        if h_connect.is_null() {
            WinHttpCloseHandle(h_session);
            return Err("Failed to connect to update server.".into());
        }

        let method = wide("GET");
        let path_w = wide(path);
        let h_request = WinHttpOpenRequest(
            h_connect,
            method.as_ptr(),
            path_w.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_request.is_null() {
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("Failed to create HTTPS request.".into());
        }

        let sent = WinHttpSendRequest(h_request, null(), 0, null_mut(), 0, 0, 0);
        if sent == 0 || WinHttpReceiveResponse(h_request, null_mut()) == 0 {
            WinHttpCloseHandle(h_request);
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("No response from update server.".into());
        }

        let mut status: u32 = 0;
        let mut status_len: u32 = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut _ as *mut _,
            &mut status_len,
            null_mut(),
        );

        let mut buf_all = Vec::new();
        loop {
            let mut avail = 0u32;
            if WinHttpQueryDataAvailable(h_request, &mut avail) == 0 || avail == 0 {
                break;
            }
            let mut chunk = vec![0u8; avail as usize];
            let mut read = 0u32;
            if WinHttpReadData(h_request, chunk.as_mut_ptr() as *mut _, avail, &mut read) == 0
                || read == 0
            {
                break;
            }
            buf_all.extend_from_slice(&chunk[..read as usize]);
            if buf_all.len() > 256 * 1024 {
                break;
            }
        }

        WinHttpCloseHandle(h_request);
        WinHttpCloseHandle(h_connect);
        WinHttpCloseHandle(h_session);

        let text = String::from_utf8(buf_all).map_err(|_| "Invalid UTF-8 response.".to_string())?;
        Ok((status, text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_cng_vector_and_version_cmp() {
        let h = sha256_bytes_hex(b"abc").expect("BCrypt SHA256 failed");
        assert_eq!(
            h,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(is_newer_version("1.0.3", "1.0.2"));
        assert!(!is_newer_version("1.0.2", "1.0.2"));
        assert!(!is_newer_version("1.0.1", "1.0.2"));
    }
}
