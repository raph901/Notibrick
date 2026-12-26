//! Pare-feu de Windows : sans autorisation, les téléphones de la maison voient une page blanche.
//! L'application demande une fois l'accord (fenêtre « Oui / Non » de Windows), puis ajoute UNE règle :
//! ce programme seulement, et seulement pour les adresses d'un réseau privé.
#[cfg(windows)]
mod w {
    use std::{os::windows::{ffi::OsStrExt, process::CommandExt}, process::Command};
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::{GetExitCodeProcess, WaitForSingleObject}, UI::{Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW}, WindowsAndMessaging::SW_HIDE}};
    const REGLE: &str = "Mes notices 3D (salle)";
    const SANS_FENETRE: u32 = 0x0800_0000;
    fn netsh(a: &[&str], brut: &str) -> bool {
        // chemin complet : jamais un autre programme du même nom, car cette étape a les droits d'administrateur
        let mut c = Command::new(super::systeme("System32\\netsh.exe"));
        c.args(["advfirewall", "firewall"]).args(a).creation_flags(SANS_FENETRE);
        if !brut.is_empty() { c.raw_arg(brut); }
        c.output().map(|o| o.status.success()).unwrap_or(false)
    }
    /// La règle existe déjà ? (lecture seule, sans droit particulier)
    pub fn ok() -> bool { netsh(&["show", "rule"], &format!("name=\"{REGLE}\"")) }
    /// Lancé avec les droits d'administrateur : enlève un ancien refus pour ce programme, puis autorise la maison.
    pub fn regler() -> i32 {
        let Ok(exe) = std::env::current_exe() else { return 2 };
        let exe = exe.display().to_string();
        netsh(&["delete", "rule"], &format!("name=all dir=in program=\"{exe}\""));
        netsh(&["delete", "rule"], &format!("name=\"{REGLE}\""));
        if netsh(&["add", "rule"], &format!("name=\"{REGLE}\" dir=in action=allow enable=yes profile=any program=\"{exe}\" remoteip=localsubnet,192.168.0.0/16,10.0.0.0/8,172.16.0.0/12")) { 0 } else { 1 }
    }
    /// Relance ce programme avec l'accord de l'utilisateur, juste pour régler le pare-feu.
    pub fn demander() -> bool {
        let Ok(exe) = std::env::current_exe() else { return false };
        let large = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
        let (v, f, p) = (large("runas".as_ref()), large(exe.as_os_str()), large("--pare-feu".as_ref()));
        unsafe {
            let mut i: SHELLEXECUTEINFOW = std::mem::zeroed();
            i.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
            i.fMask = SEE_MASK_NOCLOSEPROCESS;
            i.lpVerb = v.as_ptr();
            i.lpFile = f.as_ptr();
            i.lpParameters = p.as_ptr();
            i.nShow = SW_HIDE;
            if ShellExecuteExW(&mut i) == 0 || i.hProcess.is_null() { return false }
            WaitForSingleObject(i.hProcess, 60_000);
            let mut code = 1u32;
            GetExitCodeProcess(i.hProcess, &mut code);
            CloseHandle(i.hProcess);
            code == 0
        }
    }
}
/// Un programme de Windows, par son chemin complet.
#[cfg(windows)]
pub fn systeme(p: &str) -> std::path::PathBuf {
    use windows_sys::Win32::System::SystemInformation::GetWindowsDirectoryW;
    let mut b = [0u16; 300];
    let n = unsafe { GetWindowsDirectoryW(b.as_mut_ptr(), b.len() as u32) } as usize;
    let d = if n > 0 && n < b.len() { String::from_utf16_lossy(&b[..n]) } else { "C:\\Windows".into() };
    std::path::Path::new(&d).join(p)
}
#[cfg(windows)]
pub use w::*;
#[cfg(not(windows))]
pub fn ok() -> bool { true }
#[cfg(not(windows))]
pub fn regler() -> i32 { 0 }
#[cfg(not(windows))]
pub fn demander() -> bool { true }
