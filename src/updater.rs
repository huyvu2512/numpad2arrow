use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpReadData, WinHttpReceiveResponse, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE,
};

pub struct ReleaseInfo {
    pub version: String,
    pub html_url: String,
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
    let body = match fetch_https("api.github.com", &format!("/repos/{repo}/releases/latest")) {
        Ok(b) => b,
        Err(e) => return UpdateCheckResult::Error(e),
    };

    let Some(tag) = extract_json_string(&body, "tag_name") else {
        return UpdateCheckResult::Error("Chưa có bản phát hành (Release) nào trên GitHub.".into());
    };
    let html_url = extract_json_string(&body, "html_url")
        .unwrap_or_else(|| format!("https://github.com/{repo}/releases"));

    let remote_clean = tag.trim_start_matches(['v', 'V']);
    let local_clean = current_version.trim_start_matches(['v', 'V']);

    if is_newer_version(remote_clean, local_clean) {
        UpdateCheckResult::UpdateAvailable(ReleaseInfo {
            version: tag,
            html_url,
        })
    } else {
        UpdateCheckResult::UpToDate(tag)
    }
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

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = json.find(&pat)?;
    let rest = &json[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let content = &after_colon[1..];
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

fn fetch_https(host: &str, path: &str) -> Result<String, String> {
    unsafe {
        let ua = wide("numpad2arrow-updater/1.0");
        let h_session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        );
        if h_session.is_null() {
            return Err("Không khởi tạo được kết nối mạng.".into());
        }

        let host_w = wide(host);
        let h_connect = WinHttpConnect(h_session, host_w.as_ptr(), 443, 0);
        if h_connect.is_null() {
            WinHttpCloseHandle(h_session);
            return Err("Không kết nối được tới GitHub.".into());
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
            return Err("Không tạo được yêu cầu HTTPS.".into());
        }

        let sent = windows_sys::Win32::Networking::WinHttp::WinHttpSendRequest(
            h_request,
            null(),
            0,
            null_mut(),
            0,
            0,
            0,
        );
        if sent == 0 || WinHttpReceiveResponse(h_request, null_mut()) == 0 {
            WinHttpCloseHandle(h_request);
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("Không nhận được phản hồi từ GitHub (kiểm tra mạng hoặc tên repo).".into());
        }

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

        String::from_utf8(buf_all).map_err(|_| "Dữ liệu phản hồi không hợp lệ.".into())
    }
}
