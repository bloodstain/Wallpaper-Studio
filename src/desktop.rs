use anyhow::{anyhow, Context, Result};
use std::path::Path;

#[cfg(windows)]
pub fn set_wallpaper(path: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };

    let absolute = path
        .canonicalize()
        .with_context(|| format!("invalid wallpaper path: {}", path.display()))?;
    let mut wide: Vec<u16> = absolute.as_os_str().encode_wide().chain(Some(0)).collect();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide.as_mut_ptr() as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        Err(anyhow!("Windows API SystemParametersInfoW failed"))
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
pub fn set_wallpaper(_path: &Path) -> Result<()> {
    Err(anyhow!(
        "setting desktop wallpaper is currently implemented for Windows only"
    ))
}
