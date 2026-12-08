use super::*;

pub(crate) fn status(id: &str) -> FolderStatus {
    STATUS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .ok()
        .and_then(|status| status.get(id).cloned())
        .unwrap_or_default()
}

pub(crate) fn set_error(id: &str, error: String) {
    if let Ok(mut status) = STATUS.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        let entry = status.entry(id.to_string()).or_default();
        entry.last_error = Some(error);
    }
}

pub(crate) fn mark_scanned(id: &str, pending: usize) {
    if let Ok(mut status) = STATUS.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        let entry = status.entry(id.to_string()).or_default();
        entry.last_scan = Some(now());
        entry.pending = pending;
    }
}

pub(crate) fn clear_error(id: &str) {
    if let Ok(mut status) = STATUS.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        status.entry(id.to_string()).or_default().last_error = None;
    }
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub(crate) fn default_timing() -> String {
    "natural".to_string()
}

pub(crate) fn default_interval() -> u64 {
    DEFAULT_INTERVAL
}

#[cfg(windows)]
pub(crate) fn open_identity(path: &Path) -> io::Result<(File, FileKey)> {
    use std::mem::MaybeUninit;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;

    let file = OpenOptions::new().read(true).share_mode(0).open(path)?;
    let mut information = MaybeUninit::<ByHandleFileInformation>::uninit();
    let result =
        unsafe { GetFileInformationByHandle(file.as_raw_handle(), information.as_mut_ptr()) };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    let information = unsafe { information.assume_init() };
    Ok((
        file,
        FileKey {
            volume: u64::from(information.volume),
            index: (u64::from(information.index_high) << 32) | u64::from(information.index_low),
            size: (u64::from(information.size_high) << 32) | u64::from(information.size_low),
        },
    ))
}

#[cfg(not(windows))]
pub(crate) fn open_identity(path: &Path) -> io::Result<(File, FileKey)> {
    use std::os::unix::fs::MetadataExt;

    let file = File::open(path)?;
    let metadata = file.metadata()?;
    Ok((
        file,
        FileKey {
            volume: metadata.dev(),
            index: metadata.ino(),
            size: metadata.size(),
        },
    ))
}

pub(crate) fn is_busy(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::PermissionDenied
        || matches!(error.raw_os_error(), Some(32) | Some(33))
}
