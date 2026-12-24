use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::core::*;
fn main() {
    // Đọc ghi file txt (đường dẫn và nội dung có tiếng việt) sử dụng win API.
    // Ví dụ: Ghi chữ "Xin chào thế giới" vào file txt, đọc ra và hiển thị lên console.

    let file_path = w!("đầu_vào.txt"); // sử dụng PathBuf
    let content = "Xin chào thế giới";
    let bytes = content.as_bytes();
    let mut bytes_written = 0u32;

    // pathbuf.as_os_str.econde_wide().chain(0).collect::Vec<u16>

    unsafe {
        // Write
        let handle = match CreateFileW(
            file_path,
            GENERIC_READ.0 | GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            None,
        ) {
            Ok(h) => h,
            Err(e) => {
                println!("Failed to open file: {e}");
                return;
            }
        };

        if let Err(e) = WriteFile(
            handle,
            Some(bytes),
            Some(&mut bytes_written),
            None
        ) {
            println!("Failed to write file: {e}");
            let _ = CloseHandle(handle);
            return;
        } 

        // Read
        let mut buffer = [0u8; 1024];
        let mut bytes_read = 0u32;

        SetFilePointer(handle, 0, None, FILE_BEGIN);
        if let Err(e) = ReadFile(
            handle,
            Some(&mut buffer),
            Some(&mut bytes_read),
            None,
        ) {
            println!("Failed to read file: {e}");
            let _ = CloseHandle(handle);
            return;
        } else {
            let cnt = bytes_read as usize;
            let used_bytes = &buffer[0..cnt];
            let text = String::from_utf8_lossy(used_bytes);

            println!("{text}");

        }
        // let _ = CloseHandle(handle);
    };
}
