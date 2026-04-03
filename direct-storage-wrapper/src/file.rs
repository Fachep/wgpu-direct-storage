use direct_storage::IDStorageFile;
use windows::core::Result;
use windows::Win32::Storage::FileSystem::BY_HANDLE_FILE_INFORMATION;

impl IDStorageFileExt for IDStorageFile {
    fn close(self) {
        unsafe { self.Close() }
    }
    fn get_file_information(&self) -> Result<BY_HANDLE_FILE_INFORMATION> {
        let mut info = Default::default();
        unsafe {
            self.GetFileInformation(&mut info)?;
        }
        Ok(info)
    }
}

pub trait IDStorageFileExt: Sized {
    fn close(self);
    fn get_file_information(&self) -> Result<BY_HANDLE_FILE_INFORMATION>;
}
