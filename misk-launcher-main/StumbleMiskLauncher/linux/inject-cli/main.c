#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char *argv[]) {
    if (argc < 3) {
        fprintf(stderr, "usage: %s <pid> <dll_path>\n", argv[0]);
        return 2;
    }

    DWORD pid = (DWORD)atoi(argv[1]);
    if (pid == 0) {
        fprintf(stderr, "bad pid: %s\n", argv[1]);
        return 2;
    }

    const char *dll_path = argv[2];
    
    // Convert DLL path to wide string
    int path_len = MultiByteToWideChar(CP_UTF8, 0, dll_path, -1, NULL, 0);
    if (path_len == 0) {
        fprintf(stderr, "ERR path conversion failed\n");
        return 1;
    }
    
    wchar_t *wide_path = (wchar_t *)malloc(path_len * sizeof(wchar_t));
    MultiByteToWideChar(CP_UTF8, 0, dll_path, -1, wide_path, path_len);
    
    size_t bytes_len = path_len * sizeof(wchar_t);

    HANDLE process = OpenProcess(PROCESS_ALL_ACCESS, FALSE, pid);
    if (!process) {
        fprintf(stderr, "ERR OpenProcess failed: %lu\n", GetLastError());
        free(wide_path);
        return 1;
    }

    LPVOID buf = VirtualAllocEx(process, NULL, bytes_len, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!buf) {
        fprintf(stderr, "ERR VirtualAllocEx failed: %lu\n", GetLastError());
        CloseHandle(process);
        free(wide_path);
        return 1;
    }

    SIZE_T written = 0;
    if (!WriteProcessMemory(process, buf, wide_path, bytes_len, &written)) {
        fprintf(stderr, "ERR WriteProcessMemory failed: %lu\n", GetLastError());
        VirtualFreeEx(process, buf, 0, MEM_RELEASE);
        CloseHandle(process);
        free(wide_path);
        return 1;
    }

    HMODULE kernel32 = GetModuleHandleA("kernel32.dll");
    if (!kernel32) {
        fprintf(stderr, "ERR GetModuleHandleA(kernel32) failed: %lu\n", GetLastError());
        VirtualFreeEx(process, buf, 0, MEM_RELEASE);
        CloseHandle(process);
        free(wide_path);
        return 1;
    }

    FARPROC load_library_w = GetProcAddress(kernel32, "LoadLibraryW");
    if (!load_library_w) {
        fprintf(stderr, "ERR GetProcAddress(LoadLibraryW) failed: %lu\n", GetLastError());
        VirtualFreeEx(process, buf, 0, MEM_RELEASE);
        CloseHandle(process);
        free(wide_path);
        return 1;
    }

    HANDLE thread = CreateRemoteThread(process, NULL, 0, (LPTHREAD_START_ROUTINE)load_library_w, buf, 0, NULL);
    if (!thread) {
        fprintf(stderr, "ERR CreateRemoteThread failed: %lu\n", GetLastError());
        VirtualFreeEx(process, buf, 0, MEM_RELEASE);
        CloseHandle(process);
        free(wide_path);
        return 1;
    }

    DWORD wait = WaitForSingleObject(thread, 15000);
    if (wait != WAIT_OBJECT_0) {
        fprintf(stderr, "ERR Remote thread wait failed: %lu\n", wait);
        CloseHandle(thread);
        VirtualFreeEx(process, buf, 0, MEM_RELEASE);
        CloseHandle(process);
        free(wide_path);
        return 1;
    }

    DWORD code = 0;
    GetExitCodeThread(thread, &code);

    CloseHandle(thread);
    VirtualFreeEx(process, buf, 0, MEM_RELEASE);
    CloseHandle(process);
    free(wide_path);

    if (code == 0) {
        fprintf(stderr, "ERR LoadLibraryW returned NULL inside target process\n");
        return 1;
    }

    printf("OK injected pid=%lu\n", pid);
    return 0;
}
