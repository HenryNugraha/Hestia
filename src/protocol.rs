use std::ffi::OsStr;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

pub(crate) use platform::{
    InstanceLock, OneClickListener, bring_window_forward, hand_off, register_link_handler,
    show_message,
};
#[cfg(windows)]
pub(crate) use platform::process_image_path;

pub(crate) const PROTOCOL_VERSION: u32 = 1;
const OLDEST_RECEIVER_VERSION_NEEDED: u32 = 1;
const MAX_MESSAGE_BYTES: usize = 4096;
const LINK_SCHEME: &str = "hestia:";
const MAX_ID_DIGITS: usize = 12;
const LINK_QUOTES: &[char] = &['"', '\''];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct OneClickLink {
    pub(crate) page_id: u64,
    pub(crate) file_id: u64,
    pub(crate) is_tool: bool,
}

impl OneClickLink {
    pub(crate) fn parse(raw: &str) -> Option<Self> {
        let decoded = percent_decode(raw.trim().trim_matches(LINK_QUOTES).trim())?;
        let rest = strip_prefix_ignore_case(&decoded, LINK_SCHEME)?;
        let rest = rest.strip_prefix("//").unwrap_or(rest);
        let rest = strip_prefix_ignore_case(rest, "https://")?;
        let rest = strip_prefix_ignore_case(rest, "www.").unwrap_or(rest);
        let rest = strip_prefix_ignore_case(rest, "gamebanana.com/mmdl/")?;
        let rest = rest.strip_suffix('/').unwrap_or(rest);
        let mut parts = rest.split(',');
        let file_id = parse_id(parts.next()?)?;
        let is_tool = match parts.next()? {
            kind if kind.eq_ignore_ascii_case("mod") => false,
            kind if kind.eq_ignore_ascii_case("tool") => true,
            _ => return None,
        };
        let page_id = parse_id(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            page_id,
            file_id,
            is_tool,
        })
    }

    pub(crate) fn canonical(&self) -> String {
        let kind = if self.is_tool { "Tool" } else { "Mod" };
        format!(
            "{LINK_SCHEME}https://gamebanana.com/mmdl/{},{kind},{}",
            self.file_id, self.page_id
        )
    }
}

fn strip_prefix_ignore_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

fn parse_id(raw: &str) -> Option<u64> {
    if raw.is_empty() || raw.len() > MAX_ID_DIGITS || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u64>().ok().filter(|id| *id != 0)
}

fn percent_decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'%' {
            decoded.push(bytes[index]);
            index += 1;
            continue;
        }
        let high = char::from(*bytes.get(index + 1)?).to_digit(16)?;
        let low = char::from(*bytes.get(index + 2)?).to_digit(16)?;
        decoded.push(u8::try_from(high * 16 + low).ok()?);
        index += 3;
    }
    String::from_utf8(decoded).ok()
}

pub(crate) fn looks_like_link(arg: &OsStr) -> bool {
    let text = arg.to_string_lossy();
    strip_prefix_ignore_case(text.trim().trim_matches(LINK_QUOTES), LINK_SCHEME).is_some()
}

pub(crate) fn browser_link_argument() -> Option<String> {
    std::env::args_os()
        .nth(1)
        .filter(|arg| looks_like_link(arg))
        .map(|arg| arg.to_string_lossy().into_owned())
}

pub(crate) fn carried_link_argument() -> Option<OneClickLink> {
    std::env::args_os()
        .skip(2)
        .find(|arg| looks_like_link(arg))
        .and_then(|arg| OneClickLink::parse(&arg.to_string_lossy()))
}

#[derive(Default)]
pub(crate) struct OneClickInbox {
    state: Mutex<InboxState>,
}

#[derive(Default)]
struct InboxState {
    links: Vec<OneClickLink>,
    closed: bool,
}

impl OneClickInbox {
    fn state(&self) -> MutexGuard<'_, InboxState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn push(&self, link: OneClickLink) -> bool {
        let mut state = self.state();
        if state.closed {
            return false;
        }
        state.links.push(link);
        true
    }

    pub(crate) fn take(&self) -> Vec<OneClickLink> {
        std::mem::take(&mut self.state().links)
    }

    pub(crate) fn close(&self) {
        self.state().closed = true;
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.state().closed
    }
}

#[derive(Serialize, Deserialize)]
struct HandOffRequest {
    version: u32,
    #[serde(default = "oldest_receiver_version_needed")]
    requires: u32,
    link: String,
}

fn oldest_receiver_version_needed() -> u32 {
    OLDEST_RECEIVER_VERSION_NEEDED
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum HandOffReply {
    Accepted,
    Busy,
    BadLink,
    RestartHestia,
    BadMessage,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Serialize, Deserialize)]
struct HandOffAnswer {
    version: u32,
    reply: HandOffReply,
}

fn request_message(link: &OneClickLink) -> Vec<u8> {
    serde_json::to_vec(&HandOffRequest {
        version: PROTOCOL_VERSION,
        requires: OLDEST_RECEIVER_VERSION_NEEDED,
        link: link.canonical(),
    })
    .unwrap_or_default()
}

fn answer_message(reply: HandOffReply) -> Vec<u8> {
    serde_json::to_vec(&HandOffAnswer {
        version: PROTOCOL_VERSION,
        reply,
    })
    .unwrap_or_default()
}

fn read_answer(message: &[u8]) -> HandOffAnswer {
    serde_json::from_slice(message).unwrap_or(HandOffAnswer {
        version: 0,
        reply: HandOffReply::Unknown,
    })
}

fn read_request(message: &[u8]) -> Result<OneClickLink, HandOffReply> {
    if message.len() > MAX_MESSAGE_BYTES {
        return Err(HandOffReply::BadMessage);
    }
    let request: HandOffRequest =
        serde_json::from_slice(message).map_err(|_| HandOffReply::BadMessage)?;
    if request.requires > PROTOCOL_VERSION {
        tracing::info!(
            "1-click: a Hestia speaking version {} needs version {}, this one speaks {PROTOCOL_VERSION}",
            request.version,
            request.requires
        );
        return Err(HandOffReply::RestartHestia);
    }
    OneClickLink::parse(&request.link).ok_or(HandOffReply::BadLink)
}

type RememberLink = Box<dyn Fn(&OneClickLink) + Send>;
type WakeHestia = Box<dyn Fn() + Send>;

fn answer_request(
    message: &[u8],
    inbox: &OneClickInbox,
    remember: &dyn Fn(&OneClickLink),
    wake: &dyn Fn(),
) -> HandOffReply {
    let link = match read_request(message) {
        Ok(link) => link,
        Err(reply) => return reply,
    };
    if inbox.is_closed() {
        return HandOffReply::Busy;
    }
    remember(&link);
    if !inbox.push(link) {
        return HandOffReply::Busy;
    }
    wake();
    HandOffReply::Accepted
}

pub(crate) enum LockAttempt {
    Acquired(InstanceLock),
    HeldElsewhere,
}

pub(crate) enum HandOff {
    Delivered,
    TakeOver(InstanceLock),
    Failed(HandOffFailure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HandOffFailure {
    NoReply,
    OtherProgram(PathBuf),
    OlderHestia,
    Refused,
}

#[cfg(windows)]
mod platform {
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use anyhow::Context;
    use windows::Win32::Foundation::{
        CloseHandle, E_ACCESSDENIED, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_IO_PENDING,
        ERROR_MORE_DATA, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, ERROR_SUCCESS,
        GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, HLOCAL, HWND, LPARAM, LocalFree,
        WAIT_EVENT, WAIT_OBJECT_0, WIN32_ERROR, WPARAM,
    };
    use windows::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        SDDL_REVISION_1,
    };
    use windows::Win32::Security::{
        GetTokenInformation, PSECURITY_DESCRIPTOR, PSID, SECURITY_ATTRIBUTES,
        TOKEN_INFORMATION_CLASS, TOKEN_QUERY, TOKEN_USER, TokenSessionId, TokenUser,
    };
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE,
        OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, SECURITY_IDENTIFICATION,
        SECURITY_SQOS_PRESENT, WriteFile,
    };
    use windows::Win32::System::IO::{
        CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED,
    };
    use windows::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId,
        GetNamedPipeServerProcessId, PIPE_READMODE_MESSAGE, PIPE_REJECT_REMOTE_CLIENTS,
        PIPE_TYPE_MESSAGE, PIPE_WAIT, SetNamedPipeHandleState,
    };
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
        RegCreateKeyExW, RegSetValueExW,
    };
    use windows::Win32::System::Threading::{
        CreateEventW, CreateMutexW, GetCurrentProcess, INFINITE, OpenProcess, OpenProcessToken,
        PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
        SetEvent, WaitForMultipleObjects, WaitForSingleObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, IsIconic, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MB_TOPMOST,
        MessageBoxW, PostMessageW, SC_RESTORE, SetForegroundWindow, WM_SYSCOMMAND,
    };
    use windows::core::{HRESULT, HSTRING, PCWSTR, PWSTR};

    use super::{
        HandOff, HandOffFailure, HandOffReply, LockAttempt, MAX_MESSAGE_BYTES, OneClickInbox,
        OneClickLink, RememberLink, WakeHestia, answer_message, answer_request, read_answer,
        request_message,
    };

    const INSTANCE_LOCK_NAME: &str = "Local\\Hestia-Mod-Manager-Single-Instance";
    const PIPE_NAME_PREFIX: &str = r"\\.\pipe\Hestia-Mod-Manager-1-Click";
    const PIPE_RETRY_DELAY: Duration = Duration::from_millis(250);
    const PIPE_BLOCKED_REPORT_AFTER: Duration = Duration::from_secs(10);
    const REQUEST_READ_TIMEOUT: Duration = Duration::from_secs(2);
    const WRITE_TIMEOUT: Duration = Duration::from_secs(2);
    const CLIENT_CLOSE_WAIT: Duration = Duration::from_secs(1);
    const ANSWER_TIMEOUT: Duration = Duration::from_secs(8);
    const HAND_OFF_PATIENCE: Duration = Duration::from_secs(10);
    const HAND_OFF_RETRY_DELAY: Duration = Duration::from_millis(250);

    pub(super) struct OwnedHandle(pub(super) HANDLE);

    unsafe impl Send for OwnedHandle {}
    unsafe impl Sync for OwnedHandle {}

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                let _ = unsafe { CloseHandle(self.0) };
            }
        }
    }

    fn manual_reset_event() -> Option<OwnedHandle> {
        unsafe { CreateEventW(None, true, false, PCWSTR::null()) }
            .ok()
            .map(OwnedHandle)
    }

    pub(super) fn is_win32_error(err: &windows::core::Error, code: WIN32_ERROR) -> bool {
        err.code() == HRESULT::from_win32(code.0)
    }

    fn millis(duration: Duration) -> u32 {
        u32::try_from(duration.as_millis()).unwrap_or(u32::MAX)
    }

    pub(super) struct UserIdentity {
        pub(super) sid: String,
        session: u32,
    }

    pub(super) fn current_user() -> Option<UserIdentity> {
        let mut token = HANDLE::default();
        unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.ok()?;
        let token = OwnedHandle(token);
        let user = token_information(token.0, TokenUser)?;
        let sid = unsafe { (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid };
        let sid = sid_text(sid)?;
        let session = token_information(token.0, TokenSessionId)?;
        let session = u32::try_from(*session.first()? & u64::from(u32::MAX)).ok()?;
        Some(UserIdentity { sid, session })
    }

    pub(super) fn token_information(
        token: HANDLE,
        class: TOKEN_INFORMATION_CLASS,
    ) -> Option<Vec<u64>> {
        let mut needed = 0u32;
        let _ = unsafe { GetTokenInformation(token, class, None, 0, &mut needed) };
        if needed == 0 {
            return None;
        }
        let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
        unsafe {
            GetTokenInformation(
                token,
                class,
                Some(buffer.as_mut_ptr().cast()),
                needed,
                &mut needed,
            )
        }
        .ok()?;
        Some(buffer)
    }

    fn sid_text(sid: PSID) -> Option<String> {
        let mut text = PWSTR::null();
        unsafe { ConvertSidToStringSidW(sid, &mut text) }.ok()?;
        let value = unsafe { text.to_string() }.ok();
        let _ = unsafe { LocalFree(Some(HLOCAL(text.0.cast()))) };
        value
    }

    pub(super) fn pipe_name(user: &UserIdentity) -> String {
        format!("{PIPE_NAME_PREFIX}-{}-{}", user.sid, user.session)
    }

    pub(crate) fn process_image_path(pid: u32) -> Option<PathBuf> {
        let process = OwnedHandle(
            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?,
        );
        let mut buffer = vec![0u16; 32_768];
        let mut length = buffer.len() as u32;
        unsafe {
            QueryFullProcessImageNameW(
                process.0,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
        }
        .ok()?;
        (length > 0).then(|| PathBuf::from(OsString::from_wide(&buffer[..length as usize])))
    }

    pub(super) fn same_file(a: &Path, b: &Path) -> bool {
        let lowered = |path: &Path| path.to_string_lossy().to_lowercase();
        match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
            (Ok(a), Ok(b)) => lowered(&a) == lowered(&b),
            _ => lowered(a) == lowered(b),
        }
    }

    #[derive(Clone, Copy)]
    pub(super) enum PipeLabel {
        Medium,
        #[cfg(test)]
        Low,
    }

    impl PipeLabel {
        fn sddl(self) -> &'static str {
            match self {
                Self::Medium => "ME",
                #[cfg(test)]
                Self::Low => "LW",
            }
        }
    }

    struct PipeSecurity(PSECURITY_DESCRIPTOR);

    impl PipeSecurity {
        fn new(user_sid: &str, label: PipeLabel) -> Option<Self> {
            let sddl = HSTRING::from(format!(
                "D:P(D;;GA;;;NU)(A;;GA;;;{user_sid})S:(ML;;NW;;;{})",
                label.sddl()
            ));
            let mut descriptor = PSECURITY_DESCRIPTOR::default();
            unsafe {
                ConvertStringSecurityDescriptorToSecurityDescriptorW(
                    &sddl,
                    SDDL_REVISION_1,
                    &mut descriptor,
                    None,
                )
            }
            .ok()?;
            Some(Self(descriptor))
        }

        fn attributes(&self) -> SECURITY_ATTRIBUTES {
            SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: self.0.0,
                bInheritHandle: false.into(),
            }
        }
    }

    impl Drop for PipeSecurity {
        fn drop(&mut self) {
            let _ = unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
        }
    }

    pub(super) struct ListenerConfig {
        pub(super) pipe_name: String,
        pub(super) user_sid: String,
        pub(super) label: PipeLabel,
        pub(super) allowed_client: PathBuf,
    }

    impl ListenerConfig {
        fn for_this_hestia() -> Option<Self> {
            let user = current_user()?;
            let allowed_client = std::env::current_exe().ok()?;
            Some(Self {
                pipe_name: pipe_name(&user),
                user_sid: user.sid,
                label: PipeLabel::Medium,
                allowed_client,
            })
        }
    }

    pub(crate) struct OneClickListener {
        stop: Arc<OwnedHandle>,
        thread: Option<std::thread::JoinHandle<()>>,
    }

    impl OneClickListener {
        pub(crate) fn start(
            inbox: Arc<OneClickInbox>,
            remember: RememberLink,
            wake: WakeHestia,
        ) -> Option<Self> {
            let Some(config) = ListenerConfig::for_this_hestia() else {
                tracing::warn!("1-click: could not work out the private line's name");
                return None;
            };
            Self::start_with(config, inbox, remember, wake)
        }

        pub(super) fn start_with(
            config: ListenerConfig,
            inbox: Arc<OneClickInbox>,
            remember: RememberLink,
            wake: WakeHestia,
        ) -> Option<Self> {
            let stop = Arc::new(manual_reset_event()?);
            let thread_stop = Arc::clone(&stop);
            let thread = std::thread::Builder::new()
                .name("hestia-one-click".to_owned())
                .spawn(move || serve(&config, &thread_stop, &inbox, &*remember, &*wake))
                .ok()?;
            Some(Self {
                stop,
                thread: Some(thread),
            })
        }

        pub(crate) fn stop(&mut self) {
            let _ = unsafe { SetEvent(self.stop.0) };
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
        }
    }

    impl Drop for OneClickListener {
        fn drop(&mut self) {
            self.stop();
        }
    }

    fn wait_for_stop(stop: &OwnedHandle, timeout: Duration) -> bool {
        (unsafe { WaitForSingleObject(stop.0, millis(timeout)) }) == WAIT_OBJECT_0
    }

    fn serve(
        config: &ListenerConfig,
        stop: &OwnedHandle,
        inbox: &OneClickInbox,
        remember: &dyn Fn(&OneClickLink),
        wake: &dyn Fn(),
    ) {
        let Some(security) = PipeSecurity::new(&config.user_sid, config.label) else {
            tracing::warn!("1-click: could not set the private line's permissions");
            return;
        };
        let started = Instant::now();
        let mut reported_blocked = false;
        loop {
            let Some(pipe) = create_pipe(&config.pipe_name, &security) else {
                if !reported_blocked && started.elapsed() >= PIPE_BLOCKED_REPORT_AFTER {
                    tracing::warn!(
                        "1-click: could not open the private line {}; another program may hold its name",
                        config.pipe_name
                    );
                    reported_blocked = true;
                }
                if wait_for_stop(stop, PIPE_RETRY_DELAY) {
                    return;
                }
                continue;
            };
            if reported_blocked {
                tracing::info!("1-click: the private line is open now");
                reported_blocked = false;
            }
            loop {
                match accept_client(&pipe, stop) {
                    Accept::Stopped => return,
                    Accept::Broken => break,
                    Accept::Again => {}
                    Accept::Connected => {
                        serve_client(&pipe, config, inbox, remember, wake);
                        let _ = unsafe { DisconnectNamedPipe(pipe.0) };
                    }
                }
                if wait_for_stop(stop, Duration::ZERO) {
                    return;
                }
            }
            drop(pipe);
            if wait_for_stop(stop, PIPE_RETRY_DELAY) {
                return;
            }
        }
    }

    fn create_pipe(name: &str, security: &PipeSecurity) -> Option<OwnedHandle> {
        let attributes = security.attributes();
        let size = MAX_MESSAGE_BYTES as u32;
        let handle = unsafe {
            CreateNamedPipeW(
                &HSTRING::from(name),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                size,
                size,
                0,
                Some(&attributes),
            )
        };
        (!handle.is_invalid()).then_some(OwnedHandle(handle))
    }

    enum Accept {
        Connected,
        Again,
        Broken,
        Stopped,
    }

    fn accept_client(pipe: &OwnedHandle, stop: &OwnedHandle) -> Accept {
        let Some(event) = manual_reset_event() else {
            return Accept::Broken;
        };
        let mut overlapped = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        match unsafe { ConnectNamedPipe(pipe.0, Some(&mut overlapped)) } {
            Ok(()) => return Accept::Connected,
            Err(err) if is_win32_error(&err, ERROR_PIPE_CONNECTED) => return Accept::Connected,
            Err(err) if is_win32_error(&err, ERROR_NO_DATA) => {
                let _ = unsafe { DisconnectNamedPipe(pipe.0) };
                return Accept::Again;
            }
            Err(err) if is_win32_error(&err, ERROR_IO_PENDING) => {}
            Err(_) => return Accept::Broken,
        }
        let waited = unsafe { WaitForMultipleObjects(&[stop.0, event.0], false, INFINITE) };
        if waited != WAIT_EVENT(WAIT_OBJECT_0.0 + 1) {
            cancel_and_wait(pipe.0, &overlapped);
            return if waited == WAIT_OBJECT_0 {
                Accept::Stopped
            } else {
                Accept::Broken
            };
        }
        let mut transferred = 0u32;
        match unsafe { GetOverlappedResult(pipe.0, &overlapped, &mut transferred, false) } {
            Ok(()) => Accept::Connected,
            Err(_) => Accept::Broken,
        }
    }

    fn cancel_and_wait(handle: HANDLE, overlapped: &OVERLAPPED) {
        let _ = unsafe { CancelIoEx(handle, Some(overlapped)) };
        let mut transferred = 0u32;
        let _ = unsafe { GetOverlappedResult(handle, overlapped, &mut transferred, true) };
    }

    fn serve_client(
        pipe: &OwnedHandle,
        config: &ListenerConfig,
        inbox: &OneClickInbox,
        remember: &dyn Fn(&OneClickLink),
        wake: &dyn Fn(),
    ) {
        if !client_is_allowed(pipe.0, &config.allowed_client) {
            return;
        }
        let reply = match read_message(pipe.0, REQUEST_READ_TIMEOUT) {
            ReadOutcome::Message(message) => answer_request(&message, inbox, remember, wake),
            ReadOutcome::TooLarge => HandOffReply::BadMessage,
            ReadOutcome::Failed => return,
        };
        if write_message(pipe.0, &answer_message(reply), WRITE_TIMEOUT) {
            let _ = read_message(pipe.0, CLIENT_CLOSE_WAIT);
        }
    }

    fn client_is_allowed(pipe: HANDLE, allowed: &Path) -> bool {
        let mut pid = 0u32;
        if unsafe { GetNamedPipeClientProcessId(pipe, &mut pid) }.is_err() || pid == 0 {
            return false;
        }
        let allowed_client =
            process_image_path(pid).is_some_and(|client| same_file(&client, allowed));
        if !allowed_client {
            tracing::warn!("1-click: refused a program that is not this Hestia (process {pid})");
        }
        allowed_client
    }

    pub(super) enum ReadOutcome {
        Message(Vec<u8>),
        TooLarge,
        Failed,
    }

    pub(super) fn read_message(handle: HANDLE, timeout: Duration) -> ReadOutcome {
        let Some(event) = manual_reset_event() else {
            return ReadOutcome::Failed;
        };
        let mut buffer = vec![0u8; MAX_MESSAGE_BYTES];
        let mut overlapped = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        match unsafe { ReadFile(handle, Some(&mut buffer), None, Some(&mut overlapped)) } {
            Ok(()) => {}
            Err(err) if is_win32_error(&err, ERROR_IO_PENDING) => {}
            Err(err) if is_win32_error(&err, ERROR_MORE_DATA) => return ReadOutcome::TooLarge,
            Err(_) => return ReadOutcome::Failed,
        }
        let mut transferred = 0u32;
        match unsafe {
            GetOverlappedResultEx(handle, &overlapped, &mut transferred, millis(timeout), false)
        } {
            Ok(()) => {
                buffer.truncate(transferred as usize);
                ReadOutcome::Message(buffer)
            }
            Err(err) if is_win32_error(&err, ERROR_MORE_DATA) => ReadOutcome::TooLarge,
            Err(_) => {
                cancel_and_wait(handle, &overlapped);
                ReadOutcome::Failed
            }
        }
    }

    pub(super) fn write_message(handle: HANDLE, message: &[u8], timeout: Duration) -> bool {
        let Some(event) = manual_reset_event() else {
            return false;
        };
        let mut overlapped = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        match unsafe { WriteFile(handle, Some(message), None, Some(&mut overlapped)) } {
            Ok(()) => {}
            Err(err) if is_win32_error(&err, ERROR_IO_PENDING) => {}
            Err(_) => return false,
        }
        let mut transferred = 0u32;
        match unsafe {
            GetOverlappedResultEx(handle, &overlapped, &mut transferred, millis(timeout), false)
        } {
            Ok(()) => transferred as usize == message.len(),
            Err(_) => {
                cancel_and_wait(handle, &overlapped);
                false
            }
        }
    }

    pub(super) enum Connection {
        Open(OwnedHandle),
        NotListening,
        Unreachable,
    }

    pub(super) fn connect(pipe_name: &str) -> Connection {
        let opened = unsafe {
            CreateFileW(
                &HSTRING::from(pipe_name),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                None,
            )
        };
        let handle = match opened {
            Ok(handle) => OwnedHandle(handle),
            Err(err)
                if is_win32_error(&err, ERROR_FILE_NOT_FOUND)
                    || is_win32_error(&err, ERROR_PIPE_BUSY) =>
            {
                return Connection::NotListening;
            }
            Err(_) => return Connection::Unreachable,
        };
        let mode = PIPE_READMODE_MESSAGE;
        if unsafe { SetNamedPipeHandleState(handle.0, Some(&mode), None, None) }.is_err() {
            return Connection::Unreachable;
        }
        Connection::Open(handle)
    }

    enum Attempt {
        Answered(super::HandOffAnswer),
        NotListening,
        OtherProgram(Option<PathBuf>),
        NoAnswer,
    }

    fn send_once(pipe_name: &str, expected_server: &Path, link: &OneClickLink) -> Attempt {
        let handle = match connect(pipe_name) {
            Connection::Open(handle) => handle,
            Connection::NotListening => return Attempt::NotListening,
            Connection::Unreachable => return Attempt::NoAnswer,
        };
        let mut server_pid = 0u32;
        if unsafe { GetNamedPipeServerProcessId(handle.0, &mut server_pid) }.is_err() {
            return Attempt::OtherProgram(None);
        }
        let server = process_image_path(server_pid);
        if !server
            .as_deref()
            .is_some_and(|server| same_file(server, expected_server))
        {
            return Attempt::OtherProgram(server);
        }
        let _ = unsafe { AllowSetForegroundWindow(server_pid) };
        if !write_message(handle.0, &request_message(link), WRITE_TIMEOUT) {
            return Attempt::NoAnswer;
        }
        match read_message(handle.0, ANSWER_TIMEOUT) {
            ReadOutcome::Message(message) => Attempt::Answered(read_answer(&message)),
            ReadOutcome::TooLarge | ReadOutcome::Failed => Attempt::NoAnswer,
        }
    }

    pub(crate) fn hand_off(link: &OneClickLink) -> HandOff {
        let (Some(user), Ok(exe)) = (current_user(), std::env::current_exe()) else {
            return HandOff::Failed(HandOffFailure::NoReply);
        };
        hand_off_to(&pipe_name(&user), &exe, link, HAND_OFF_PATIENCE, &|| {
            match InstanceLock::acquire() {
                Ok(LockAttempt::Acquired(lock)) => Some(lock),
                _ => None,
            }
        })
    }

    pub(super) fn hand_off_to(
        pipe_name: &str,
        expected_server: &Path,
        link: &OneClickLink,
        patience: Duration,
        take_over: &dyn Fn() -> Option<InstanceLock>,
    ) -> HandOff {
        let deadline = Instant::now() + patience;
        loop {
            match send_once(pipe_name, expected_server, link) {
                Attempt::Answered(answer) => match answer.reply {
                    HandOffReply::Accepted => return HandOff::Delivered,
                    HandOffReply::Busy => {}
                    HandOffReply::RestartHestia => {
                        return HandOff::Failed(HandOffFailure::OlderHestia);
                    }
                    reply => {
                        tracing::warn!(
                            "1-click: the open Hestia (version {}) refused the link: {reply:?}",
                            answer.version
                        );
                        return HandOff::Failed(HandOffFailure::Refused);
                    }
                },
                Attempt::NotListening => {}
                Attempt::OtherProgram(Some(path)) => {
                    return HandOff::Failed(HandOffFailure::OtherProgram(path));
                }
                Attempt::OtherProgram(None) | Attempt::NoAnswer => {
                    return HandOff::Failed(HandOffFailure::NoReply);
                }
            }
            if let Some(lock) = take_over() {
                return HandOff::TakeOver(lock);
            }
            if Instant::now() >= deadline {
                return HandOff::Failed(HandOffFailure::NoReply);
            }
            std::thread::sleep(HAND_OFF_RETRY_DELAY);
        }
    }

    pub(crate) struct InstanceLock {
        _held: OwnedHandle,
    }

    impl InstanceLock {
        pub(crate) fn acquire() -> anyhow::Result<LockAttempt> {
            Self::acquire_named(INSTANCE_LOCK_NAME)
        }

        pub(super) fn acquire_named(name: &str) -> anyhow::Result<LockAttempt> {
            let name = HSTRING::from(name);
            let created = unsafe { CreateMutexW(None, false, &name) };
            let last_error = unsafe { GetLastError() };
            match created {
                Ok(handle) => {
                    let handle = OwnedHandle(handle);
                    if last_error == ERROR_ALREADY_EXISTS {
                        Ok(LockAttempt::HeldElsewhere)
                    } else {
                        Ok(LockAttempt::Acquired(Self { _held: handle }))
                    }
                }
                Err(err) if err.code() == E_ACCESSDENIED => Ok(LockAttempt::HeldElsewhere),
                Err(err) => Err(anyhow::Error::new(err).context("failed to create single-instance mutex")),
            }
        }

        pub(crate) fn join_after_restart() -> Option<Self> {
            let name = HSTRING::from(INSTANCE_LOCK_NAME);
            unsafe { CreateMutexW(None, false, &name) }
                .ok()
                .map(|handle| Self {
                    _held: OwnedHandle(handle),
                })
        }
    }

    struct RegistryKey(HKEY);

    impl RegistryKey {
        fn create(parent: HKEY, path: &str) -> anyhow::Result<Self> {
            let mut key = HKEY::default();
            let status = unsafe {
                RegCreateKeyExW(
                    parent,
                    &HSTRING::from(path),
                    None,
                    PCWSTR::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    None,
                    &mut key,
                    None,
                )
            };
            anyhow::ensure!(
                status == ERROR_SUCCESS,
                "failed to open registry key {path} (error {})",
                status.0
            );
            Ok(Self(key))
        }

        fn set(&self, name: Option<&str>, value: &[u16]) -> anyhow::Result<()> {
            let name = name.map(HSTRING::from);
            let name = name
                .as_ref()
                .map_or(PCWSTR::null(), |name| PCWSTR(name.as_ptr()));
            let bytes: Vec<u8> = value
                .iter()
                .chain(std::iter::once(&0))
                .flat_map(|unit| unit.to_le_bytes())
                .collect();
            let status = unsafe { RegSetValueExW(self.0, name, None, REG_SZ, Some(&bytes)) };
            anyhow::ensure!(
                status == ERROR_SUCCESS,
                "failed to write registry value (error {})",
                status.0
            );
            Ok(())
        }
    }

    impl Drop for RegistryKey {
        fn drop(&mut self) {
            let _ = unsafe { RegCloseKey(self.0) };
        }
    }

    fn utf16(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    pub(crate) fn register_link_handler() -> anyhow::Result<()> {
        let exe = std::env::current_exe().context("failed to locate the Hestia executable")?;
        let quoted_exe: Vec<u16> = utf16("\"")
            .into_iter()
            .chain(exe.as_os_str().encode_wide())
            .chain(utf16("\""))
            .collect();
        let root = RegistryKey::create(HKEY_CURRENT_USER, r"Software\Classes\hestia")?;
        root.set(None, &utf16("URL:Hestia"))?;
        root.set(Some("URL Protocol"), &[])?;
        RegistryKey::create(root.0, "DefaultIcon")?
            .set(None, &[quoted_exe.clone(), utf16(",0")].concat())?;
        RegistryKey::create(root.0, r"shell\open\command")?
            .set(None, &[quoted_exe, utf16(" \"%1\"")].concat())?;
        Ok(())
    }

    pub(crate) fn show_message(text: &str) {
        let text = HSTRING::from(text);
        let caption = HSTRING::from("Hestia");
        unsafe {
            MessageBoxW(
                None,
                &text,
                &caption,
                MB_OK | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
            )
        };
    }

    pub(crate) fn bring_window_forward(window: i64) {
        let hwnd = HWND(window as isize as *mut c_void);
        if hwnd.0.is_null() {
            return;
        }
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = PostMessageW(
                    Some(hwnd),
                    WM_SYSCOMMAND,
                    WPARAM(SC_RESTORE as usize),
                    LPARAM(0),
                );
            }
            let _ = SetForegroundWindow(hwnd);
        }
    }

    #[cfg(test)]
    pub(super) mod test_support {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStrExt;
        use std::path::Path;
        use std::sync::Arc;
        use std::time::Duration;

        use windows::Win32::Foundation::{E_ACCESSDENIED, HANDLE, HLOCAL, LocalFree, WAIT_OBJECT_0};
        use windows::Win32::Security::Authorization::ConvertStringSidToSidW;
        use windows::Win32::Security::{
            DuplicateTokenEx, GetLengthSid, GetSidSubAuthority, GetSidSubAuthorityCount, PSID,
            SID_AND_ATTRIBUTES, SecurityImpersonation, SetTokenInformation, TOKEN_ACCESS_MASK,
            TOKEN_ADJUST_DEFAULT, TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_MANDATORY_LABEL,
            TOKEN_QUERY, TokenIntegrityLevel, TokenPrimary,
        };
        use windows::Win32::Storage::FileSystem::{
            CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE, OPEN_EXISTING,
        };
        use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE};
        use windows::Win32::System::Threading::{
            CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateProcessAsUserW,
            GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, PROCESS_INFORMATION,
            STARTUPINFOW, WaitForSingleObject,
        };
        use windows::core::{HSTRING, PCWSTR, PWSTR, w};

        use super::super::{OneClickInbox, OneClickLink};
        use super::{
            Connection, InstanceLock, ListenerConfig, OneClickListener, OwnedHandle, PipeLabel,
            ReadOutcome, connect, current_user, read_message, token_information, write_message,
        };

        const SE_GROUP_INTEGRITY: u32 = 0x20;
        const LOW_INTEGRITY_RID: u32 = 0x1000;
        pub(in super::super) const CHILD_TASK_ENV: &str = "HESTIA_ONE_CLICK_TEST_CHILD";
        pub(in super::super) const CHILD_AS_EXPECTED: u32 = 42;
        const CHILD_NOT_AS_EXPECTED: u32 = 43;
        const CHILD_ERROR: u32 = 44;
        const CHILD_NOT_LOW: u32 = 45;

        pub(in super::super) fn user_sid() -> String {
            current_user().expect("current user").sid
        }

        pub(in super::super) fn listener(
            pipe_name: &str,
            label: PipeLabel,
            allowed_client: &Path,
            inbox: Arc<OneClickInbox>,
            remembered: Arc<std::sync::Mutex<Vec<OneClickLink>>>,
        ) -> OneClickListener {
            OneClickListener::start_with(
                ListenerConfig {
                    pipe_name: pipe_name.to_owned(),
                    user_sid: user_sid(),
                    label,
                    allowed_client: allowed_client.to_path_buf(),
                },
                inbox,
                Box::new(move |link| remembered.lock().unwrap().push(*link)),
                Box::new(|| {}),
            )
            .expect("listener starts")
        }

        pub(in super::super) fn send_raw(
            pipe_name: &str,
            message: &[u8],
        ) -> Option<Vec<u8>> {
            for _ in 0..40 {
                match connect(pipe_name) {
                    Connection::Open(handle) => {
                        if !write_message(handle.0, message, Duration::from_secs(2)) {
                            return None;
                        }
                        return match read_message(handle.0, Duration::from_secs(5)) {
                            ReadOutcome::Message(answer) => Some(answer),
                            _ => None,
                        };
                    }
                    Connection::NotListening => std::thread::sleep(Duration::from_millis(50)),
                    Connection::Unreachable => return None,
                }
            }
            None
        }

        fn own_integrity_rid() -> Option<u32> {
            let mut token = HANDLE::default();
            unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.ok()?;
            let token = OwnedHandle(token);
            let label = token_information(token.0, TokenIntegrityLevel)?;
            let sid = unsafe { (*label.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid };
            let count = unsafe { *GetSidSubAuthorityCount(sid) };
            (count > 0).then(|| unsafe { *GetSidSubAuthority(sid, u32::from(count) - 1) })
        }

        pub(in super::super) fn run_child_task(task: &str) -> u32 {
            if own_integrity_rid() != Some(LOW_INTEGRITY_RID) {
                return CHILD_NOT_LOW;
            }
            let mut parts = task.split('|');
            let as_expected = match (parts.next(), parts.next(), parts.next()) {
                (Some("send"), Some(pipe_name), Some(link)) => {
                    let (Some(link), Ok(exe)) = (OneClickLink::parse(link), std::env::current_exe())
                    else {
                        return CHILD_ERROR;
                    };
                    matches!(
                        super::hand_off_to(pipe_name, &exe, &link, Duration::from_secs(10), &|| None),
                        super::HandOff::Delivered
                    )
                }
                (Some("open"), Some(pipe_name), None) => {
                    let opened = unsafe {
                        CreateFileW(
                            &HSTRING::from(pipe_name),
                            GENERIC_READ.0 | GENERIC_WRITE.0,
                            FILE_SHARE_NONE,
                            None,
                            OPEN_EXISTING,
                            FILE_FLAG_OVERLAPPED,
                            None,
                        )
                    };
                    match opened {
                        Ok(handle) => {
                            drop(OwnedHandle(handle));
                            false
                        }
                        Err(err) => err.code() == E_ACCESSDENIED,
                    }
                }
                (Some("lock"), Some(name), None) => match InstanceLock::acquire_named(name) {
                    Ok(super::LockAttempt::HeldElsewhere) => true,
                    Ok(super::LockAttempt::Acquired(_)) => false,
                    Err(_) => return CHILD_ERROR,
                },
                _ => return CHILD_ERROR,
            };
            if as_expected {
                CHILD_AS_EXPECTED
            } else {
                CHILD_NOT_AS_EXPECTED
            }
        }

        pub(in super::super) fn run_low_integrity_child(test_name: &str, task: &str) -> u32 {
            let mut token = HANDLE::default();
            unsafe {
                OpenProcessToken(
                    GetCurrentProcess(),
                    TOKEN_DUPLICATE | TOKEN_ADJUST_DEFAULT | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY,
                    &mut token,
                )
            }
            .expect("open own token");
            let token = OwnedHandle(token);
            let mut low_token = HANDLE::default();
            unsafe {
                DuplicateTokenEx(
                    token.0,
                    TOKEN_ACCESS_MASK(0),
                    None,
                    SecurityImpersonation,
                    TokenPrimary,
                    &mut low_token,
                )
            }
            .expect("duplicate own token");
            let low_token = OwnedHandle(low_token);
            let mut low_sid = PSID::default();
            unsafe { ConvertStringSidToSidW(w!("S-1-16-4096"), &mut low_sid) }
                .expect("low integrity sid");
            let label = TOKEN_MANDATORY_LABEL {
                Label: SID_AND_ATTRIBUTES {
                    Sid: low_sid,
                    Attributes: SE_GROUP_INTEGRITY,
                },
            };
            let label_size =
                std::mem::size_of::<TOKEN_MANDATORY_LABEL>() as u32 + unsafe { GetLengthSid(low_sid) };
            let lowered = unsafe {
                SetTokenInformation(
                    low_token.0,
                    TokenIntegrityLevel,
                    std::ptr::from_ref(&label).cast(),
                    label_size,
                )
            };
            let _ = unsafe { LocalFree(Some(HLOCAL(low_sid.0))) };
            lowered.expect("lower the token to low integrity");

            let exe = std::env::current_exe().expect("test executable");
            let mut command: Vec<u16> = std::iter::once(u16::from(b'"'))
                .chain(exe.as_os_str().encode_wide())
                .chain(
                    format!("\" {test_name} --exact --ignored --test-threads=1 -q")
                        .encode_utf16(),
                )
                .chain(std::iter::once(0))
                .collect();
            let mut environment: Vec<u16> = Vec::new();
            let task_entry = (OsString::from(CHILD_TASK_ENV), OsString::from(task));
            for (key, value) in std::env::vars_os()
                .filter(|(key, _)| key != CHILD_TASK_ENV)
                .chain(std::iter::once(task_entry))
            {
                environment.extend(key.encode_wide());
                environment.push(u16::from(b'='));
                environment.extend(value.encode_wide());
                environment.push(0);
            }
            environment.push(0);

            let startup = STARTUPINFOW {
                cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                ..Default::default()
            };
            let mut process = PROCESS_INFORMATION::default();
            unsafe {
                CreateProcessAsUserW(
                    Some(low_token.0),
                    PCWSTR::null(),
                    Some(PWSTR(command.as_mut_ptr())),
                    None,
                    None,
                    false,
                    CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
                    Some(environment.as_ptr().cast()),
                    PCWSTR::null(),
                    &startup,
                    &mut process,
                )
            }
            .expect("start the low-integrity child");
            let child = OwnedHandle(process.hProcess);
            drop(OwnedHandle(process.hThread));
            assert_eq!(
                unsafe { WaitForSingleObject(child.0, 120_000) },
                WAIT_OBJECT_0,
                "low-integrity child did not finish"
            );
            let mut exit_code = 0u32;
            unsafe { GetExitCodeProcess(child.0, &mut exit_code) }.expect("child exit code");
            exit_code
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use super::{HandOff, HandOffFailure, LockAttempt, OneClickInbox, OneClickLink, RememberLink, WakeHestia};
    use std::sync::Arc;

    pub(crate) struct OneClickListener;

    impl OneClickListener {
        pub(crate) fn start(
            _inbox: Arc<OneClickInbox>,
            _remember: RememberLink,
            _wake: WakeHestia,
        ) -> Option<Self> {
            None
        }

        pub(crate) fn stop(&mut self) {}
    }

    pub(crate) struct InstanceLock;

    impl InstanceLock {
        pub(crate) fn acquire() -> anyhow::Result<LockAttempt> {
            Ok(LockAttempt::Acquired(InstanceLock))
        }

        pub(crate) fn join_after_restart() -> Option<Self> {
            Some(InstanceLock)
        }
    }

    pub(crate) fn hand_off(_link: &OneClickLink) -> HandOff {
        HandOff::Failed(HandOffFailure::NoReply)
    }

    pub(crate) fn register_link_handler() -> anyhow::Result<()> {
        Ok(())
    }

    pub(crate) fn show_message(text: &str) {
        eprintln!("{text}");
    }

    pub(crate) fn bring_window_forward(_window: i64) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(page_id: u64, file_id: u64, is_tool: bool) -> OneClickLink {
        OneClickLink {
            page_id,
            file_id,
            is_tool,
        }
    }

    #[test]
    fn gamebanana_links_keep_only_their_numbers() {
        assert_eq!(
            OneClickLink::parse("hestia:https://gamebanana.com/mmdl/1234567,Mod,654321"),
            Some(link(654321, 1234567, false))
        );
        assert_eq!(
            OneClickLink::parse("HESTIA:HTTPS://GameBanana.com/mmdl/12,tool,34/"),
            Some(link(34, 12, true))
        );
        assert_eq!(
            OneClickLink::parse("  \"hestia:https://www.gamebanana.com/mmdl/12%2CMod%2c34\"  "),
            Some(link(34, 12, false))
        );
        assert_eq!(
            OneClickLink::parse("hestia://https://gamebanana.com/mmdl/12,Mod,34"),
            Some(link(34, 12, false))
        );
    }

    #[test]
    fn links_outside_the_exact_shape_are_refused() {
        for raw in [
            "",
            "hestia:",
            "hestia:https://gamebanana.com/mmdl/1234567",
            "hestia:https://gamebanana.com/mmdl/12,Mod",
            "hestia:https://gamebanana.com/mmdl/12,Mod,34,56",
            "hestia:https://gamebanana.com/mmdl/12,Sound,34",
            "hestia:https://gamebanana.com/mmdl/0,Mod,34",
            "hestia:https://gamebanana.com/mmdl/12,Mod,0",
            "hestia:https://gamebanana.com/mmdl/1234567890123,Mod,34",
            "hestia:https://gamebanana.com/mmdl/-12,Mod,34",
            "hestia:https://gamebanana.com/mmdl/+12,Mod,34",
            "hestia:https://gamebanana.com/mmdl/12,Mod,34x",
            "hestia:http://gamebanana.com/mmdl/12,Mod,34",
            "hestia:https://gamebanana.com.evil.example/mmdl/12,Mod,34",
            "hestia:https://evil.example/gamebanana.com/mmdl/12,Mod,34",
            "hestia:https://gamebanana.com/dl/12,Mod,34",
            "https://gamebanana.com/mmdl/12,Mod,34",
            "hestia:https://gamebanana.com/mmdl/12,Mod,34%",
            "hestia:https://gamebanana.com/mmdl/12,Mod,34%zz",
            "hestia:https://gamebanana.com/mmdl/12,Mod,34\" --after-update \"x",
        ] {
            assert_eq!(OneClickLink::parse(raw), None, "{raw}");
        }
    }

    #[test]
    fn canonical_links_read_back_the_same() {
        for original in [link(654321, 1234567, false), link(34, 12, true)] {
            assert_eq!(OneClickLink::parse(&original.canonical()), Some(original));
        }
    }

    #[test]
    fn launch_arguments_are_recognized_as_links() {
        assert!(looks_like_link(OsStr::new("hestia:https://gamebanana.com/mmdl/1,Mod,2")));
        assert!(looks_like_link(OsStr::new("\"Hestia:anything\"")));
        assert!(!looks_like_link(OsStr::new("--after-update")));
        assert!(!looks_like_link(OsStr::new("C:\\hestia.exe")));
    }

    #[test]
    fn requests_follow_the_versioned_format() {
        let sent = link(34, 12, false);
        assert_eq!(read_request(&request_message(&sent)), Ok(sent));
        assert_eq!(
            read_request(
                br#"{"version":7,"requires":1,"link":"hestia:https://gamebanana.com/mmdl/12,Mod,34","later":true}"#
            ),
            Ok(sent)
        );
        assert_eq!(
            read_request(br#"{"version":2,"link":"hestia:https://gamebanana.com/mmdl/12,Mod,34"}"#),
            Ok(sent)
        );
        assert_eq!(
            read_request(
                br#"{"version":2,"requires":2,"link":"hestia:https://gamebanana.com/mmdl/12,Mod,34"}"#
            ),
            Err(HandOffReply::RestartHestia)
        );
        assert_eq!(
            read_request(br#"{"version":1,"requires":1,"link":"https://example.com"}"#),
            Err(HandOffReply::BadLink)
        );
        assert_eq!(read_request(b"not json"), Err(HandOffReply::BadMessage));
        let mut oversized = request_message(&sent);
        oversized.resize(MAX_MESSAGE_BYTES + 1, b' ');
        assert_eq!(read_request(&oversized), Err(HandOffReply::BadMessage));
    }

    #[test]
    fn answers_from_newer_hestias_still_read() {
        assert_eq!(read_answer(&answer_message(HandOffReply::Accepted)).reply, HandOffReply::Accepted);
        assert_eq!(
            read_answer(br#"{"version":3,"reply":"something_new"}"#).reply,
            HandOffReply::Unknown
        );
        assert_eq!(read_answer(b"").reply, HandOffReply::Unknown);
    }

    #[test]
    fn a_closing_hestia_answers_busy_and_remembers_nothing() {
        let inbox = OneClickInbox::default();
        let remembered = std::cell::RefCell::new(Vec::new());
        let message = request_message(&link(34, 12, false));
        assert_eq!(
            answer_request(&message, &inbox, &|link| remembered.borrow_mut().push(*link), &|| {}),
            HandOffReply::Accepted
        );
        inbox.close();
        assert_eq!(
            answer_request(&message, &inbox, &|link| remembered.borrow_mut().push(*link), &|| {}),
            HandOffReply::Busy
        );
        assert_eq!(remembered.borrow().len(), 1);
        assert_eq!(inbox.take(), vec![link(34, 12, false)]);
    }

    #[cfg(windows)]
    mod pipe {
        use std::path::PathBuf;
        use std::sync::atomic::{AtomicU32, Ordering};
        use std::sync::{Arc, Mutex};
        use std::time::{Duration, Instant};

        use super::super::platform::test_support::{
            CHILD_AS_EXPECTED, CHILD_TASK_ENV, listener, run_child_task, run_low_integrity_child,
            send_raw,
        };
        use super::super::platform::{PipeLabel, hand_off_to};
        use super::super::{
            HandOff, HandOffFailure, HandOffReply, InstanceLock, LockAttempt, MAX_MESSAGE_BYTES,
            OneClickInbox, OneClickLink, read_answer,
        };

        static NEXT_NAME: AtomicU32 = AtomicU32::new(0);

        fn unique_name(prefix: &str, tag: &str) -> String {
            format!(
                "{prefix}Hestia-Test-{}-{tag}-{}",
                std::process::id(),
                NEXT_NAME.fetch_add(1, Ordering::Relaxed)
            )
        }

        fn unique_pipe(tag: &str) -> String {
            unique_name(r"\\.\pipe\", tag)
        }

        fn this_exe() -> PathBuf {
            std::env::current_exe().unwrap()
        }

        fn sample() -> OneClickLink {
            OneClickLink {
                page_id: 654321,
                file_id: 1234567,
                is_tool: false,
            }
        }

        struct Server {
            inbox: Arc<OneClickInbox>,
            remembered: Arc<Mutex<Vec<OneClickLink>>>,
            _listener: super::super::OneClickListener,
        }

        fn server(pipe_name: &str, label: PipeLabel, allowed_client: PathBuf) -> Server {
            let inbox = Arc::new(OneClickInbox::default());
            let remembered = Arc::new(Mutex::new(Vec::new()));
            let listener = listener(
                pipe_name,
                label,
                &allowed_client,
                Arc::clone(&inbox),
                Arc::clone(&remembered),
            );
            Server {
                inbox,
                remembered,
                _listener: listener,
            }
        }

        fn child_test_name() -> String {
            let module = module_path!();
            let module = module.split_once("::").map_or(module, |(_, rest)| rest);
            format!("{module}::low_integrity_child")
        }

        #[test]
        #[ignore = "runs only as the low-integrity child of the 1-click pipe tests"]
        fn low_integrity_child() {
            if let Ok(task) = std::env::var(CHILD_TASK_ENV) {
                std::process::exit(run_child_task(&task) as i32);
            }
        }

        #[test]
        fn a_normal_copy_reaches_an_open_hestia() {
            let pipe = unique_pipe("reach");
            let server = server(&pipe, PipeLabel::Medium, this_exe());
            let handed = hand_off_to(&pipe, &this_exe(), &sample(), Duration::from_secs(5), &|| None);
            assert!(matches!(handed, HandOff::Delivered));
            assert_eq!(server.inbox.take(), vec![sample()]);
            assert_eq!(*server.remembered.lock().unwrap(), vec![sample()]);
        }

        #[test]
        fn a_copy_from_another_folder_is_cut_off_before_it_sends() {
            let pipe = unique_pipe("folder");
            let server = server(&pipe, PipeLabel::Medium, this_exe().with_file_name("elsewhere.exe"));
            let handed = hand_off_to(&pipe, &this_exe(), &sample(), Duration::from_secs(5), &|| None);
            assert!(matches!(handed, HandOff::Failed(HandOffFailure::NoReply)));
            assert!(server.inbox.take().is_empty());
            assert!(server.remembered.lock().unwrap().is_empty());
        }

        #[test]
        fn a_program_that_took_the_name_never_gets_the_link() {
            let pipe = unique_pipe("squat");
            let server = server(&pipe, PipeLabel::Medium, this_exe());
            let expected = this_exe().with_file_name("real-hestia.exe");
            let handed = hand_off_to(&pipe, &expected, &sample(), Duration::from_secs(5), &|| None);
            match handed {
                HandOff::Failed(HandOffFailure::OtherProgram(path)) => {
                    assert!(path.to_string_lossy().eq_ignore_ascii_case(&this_exe().to_string_lossy()));
                }
                _ => panic!("the link went to the wrong program"),
            }
            assert!(server.inbox.take().is_empty());
        }

        #[test]
        fn a_closing_hestia_lets_the_copy_take_over() {
            let pipe = unique_pipe("closing");
            let server = server(&pipe, PipeLabel::Medium, this_exe());
            server.inbox.close();
            let lock_name = unique_name("Local\\", "lock");
            let handed = hand_off_to(&pipe, &this_exe(), &sample(), Duration::from_secs(5), &|| {
                match InstanceLock::acquire_named(&lock_name) {
                    Ok(LockAttempt::Acquired(lock)) => Some(lock),
                    _ => None,
                }
            });
            assert!(matches!(handed, HandOff::TakeOver(_)));
            assert!(server.remembered.lock().unwrap().is_empty());
        }

        #[test]
        fn a_hestia_that_never_closes_gives_up_after_a_while() {
            let pipe = unique_pipe("stuck");
            let server = server(&pipe, PipeLabel::Medium, this_exe());
            server.inbox.close();
            let started = Instant::now();
            let handed = hand_off_to(&pipe, &this_exe(), &sample(), Duration::from_millis(600), &|| None);
            assert!(matches!(handed, HandOff::Failed(HandOffFailure::NoReply)));
            assert!(started.elapsed() < Duration::from_secs(5));
        }

        #[test]
        fn no_open_hestia_means_no_reply() {
            let pipe = unique_pipe("absent");
            let handed = hand_off_to(&pipe, &this_exe(), &sample(), Duration::from_millis(300), &|| None);
            assert!(matches!(handed, HandOff::Failed(HandOffFailure::NoReply)));
        }

        #[test]
        fn oversized_and_newer_messages_are_refused_over_the_line() {
            let pipe = unique_pipe("refuse");
            let server = server(&pipe, PipeLabel::Medium, this_exe());
            let oversized = vec![b'x'; MAX_MESSAGE_BYTES + 100];
            let answer = send_raw(&pipe, &oversized).expect("answer to an oversized message");
            assert_eq!(read_answer(&answer).reply, HandOffReply::BadMessage);
            let newer = br#"{"version":2,"requires":2,"link":"hestia:https://gamebanana.com/mmdl/1234567,Mod,654321"}"#;
            let answer = send_raw(&pipe, newer).expect("answer to a newer message");
            assert_eq!(read_answer(&answer).reply, HandOffReply::RestartHestia);
            assert!(server.inbox.take().is_empty());
        }

        #[test]
        fn the_line_closes_promptly() {
            let pipe = unique_pipe("stop");
            let mut server = server(&pipe, PipeLabel::Medium, this_exe());
            let started = Instant::now();
            server._listener.stop();
            assert!(started.elapsed() < Duration::from_secs(2));
        }

        #[test]
        fn a_second_lock_attempt_sees_hestia_open() {
            let name = unique_name("Local\\", "lock");
            let first = match InstanceLock::acquire_named(&name).unwrap() {
                LockAttempt::Acquired(lock) => lock,
                LockAttempt::HeldElsewhere => panic!("fresh lock was held"),
            };
            assert!(matches!(
                InstanceLock::acquire_named(&name).unwrap(),
                LockAttempt::HeldElsewhere
            ));
            drop(first);
            assert!(matches!(
                InstanceLock::acquire_named(&name).unwrap(),
                LockAttempt::Acquired(_)
            ));
        }

        #[test]
        fn a_sandbox_level_copy_reaches_a_line_opened_one_level_down() {
            let pipe = unique_pipe("low-reach");
            let server = server(&pipe, PipeLabel::Low, this_exe());
            let task = format!("send|{pipe}|{}", sample().canonical());
            assert_eq!(run_low_integrity_child(&child_test_name(), &task), CHILD_AS_EXPECTED);
            assert_eq!(server.inbox.take(), vec![sample()]);
        }

        #[test]
        fn a_sandboxed_program_is_refused_by_the_real_line() {
            let pipe = unique_pipe("low-refused");
            let server = server(&pipe, PipeLabel::Medium, this_exe());
            std::thread::sleep(Duration::from_millis(300));
            let task = format!("open|{pipe}");
            assert_eq!(run_low_integrity_child(&child_test_name(), &task), CHILD_AS_EXPECTED);
            assert!(server.inbox.take().is_empty());
        }

        #[test]
        fn a_sandbox_level_copy_treats_an_unreadable_lock_as_hestia_open() {
            let name = unique_name("Local\\", "low-lock");
            let _held = match InstanceLock::acquire_named(&name).unwrap() {
                LockAttempt::Acquired(lock) => lock,
                LockAttempt::HeldElsewhere => panic!("fresh lock was held"),
            };
            let task = format!("lock|{name}");
            assert_eq!(run_low_integrity_child(&child_test_name(), &task), CHILD_AS_EXPECTED);
        }
    }
}
