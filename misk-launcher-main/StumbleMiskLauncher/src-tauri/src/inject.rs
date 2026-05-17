// Standard Win32 DLL injection: OpenProcess -> VirtualAllocEx -> WriteProcessMemory
// -> CreateRemoteThread on LoadLibraryW.
//
// Compiled only on Windows. The non-Windows build path stubs this module out.

#![cfg(windows)]

use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::core::{s, PCSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
};
use windows::Win32::System::Threading::{
    CreateRemoteThread, GetExitCodeThread, OpenProcess, WaitForSingleObject,
    LPTHREAD_START_ROUTINE, PROCESS_ALL_ACCESS,
};
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;

pub fn inject_dll(pid: u32, dll_path: &Path) -> Result<(), String> {
    // Build wide path with NUL terminator.
    let wide: Vec<u16> = OsStr::new(dll_path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let bytes_len = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        let process: HANDLE = OpenProcess(PROCESS_ALL_ACCESS, false, pid)
            .map_err(|e| format!("OpenProcess({pid}) failed: {e}"))?;
        if process.is_invalid() {
            return Err(format!("OpenProcess returned invalid handle for pid {pid}"));
        }

        // Allocate room for the DLL path inside the target process.
        let remote_buf = VirtualAllocEx(
            process,
            None,
            bytes_len,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );
        if remote_buf.is_null() {
            let _ = CloseHandle(process);
            return Err("VirtualAllocEx failed".into());
        }

        // Write the wide path bytes into that buffer.
        let mut written = 0usize;
        let write_ok = WriteProcessMemory(
            process,
            remote_buf,
            wide.as_ptr() as *const c_void,
            bytes_len,
            Some(&mut written),
        );
        if write_ok.is_err() || written != bytes_len {
            let _ = VirtualFreeEx(process, remote_buf, 0, MEM_RELEASE);
            let _ = CloseHandle(process);
            return Err("WriteProcessMemory failed".into());
        }

        // Resolve LoadLibraryW from kernel32 in OUR process — same address in target.
        let kernel32 = GetModuleHandleA(s!("kernel32.dll"))
            .map_err(|e| format!("GetModuleHandleA(kernel32) failed: {e}"))?;
        let load_library_w = GetProcAddress(kernel32, PCSTR(b"LoadLibraryW\0".as_ptr()));
        let load_library_w = match load_library_w {
            Some(addr) => addr,
            None => {
                let _ = VirtualFreeEx(process, remote_buf, 0, MEM_RELEASE);
                let _ = CloseHandle(process);
                return Err("GetProcAddress(LoadLibraryW) failed".into());
            }
        };

        // Cast to thread start routine.
        let start_routine: LPTHREAD_START_ROUTINE =
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                unsafe extern "system" fn(*mut c_void) -> u32,
            >(load_library_w));

        let thread = CreateRemoteThread(
            process,
            None,
            0,
            start_routine,
            Some(remote_buf),
            0,
            None,
        )
        .map_err(|e| {
            let _ = VirtualFreeEx(process, remote_buf, 0, MEM_RELEASE);
            let _ = CloseHandle(process);
            format!("CreateRemoteThread failed: {e}")
        })?;

        // Wait up to 15s for LoadLibraryW to return.
        let wait = WaitForSingleObject(thread, 15_000);
        if wait != WAIT_OBJECT_0 {
            let _ = CloseHandle(thread);
            let _ = VirtualFreeEx(process, remote_buf, 0, MEM_RELEASE);
            let _ = CloseHandle(process);
            return Err(format!("Remote thread wait failed: {:?}", wait));
        }

        let mut exit_code: u32 = 0;
        let _ = GetExitCodeThread(thread, &mut exit_code);

        let _ = CloseHandle(thread);
        let _ = VirtualFreeEx(process, remote_buf, 0, MEM_RELEASE);
        let _ = CloseHandle(process);

        // LoadLibraryW returns NULL (0) on failure. On success it returns the HMODULE,
        // truncated to 32 bits in the thread exit code.
        if exit_code == 0 {
            return Err(
                "LoadLibraryW returned NULL inside target process (DLL load failed).".into(),
            );
        }

        Ok(())
    }
}
