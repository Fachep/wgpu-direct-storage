use std::mem::{transmute_copy, ManuallyDrop};
use std::path::Path;
use direct_storage::*;
use windows::core::{Result, HSTRING, PCSTR};
use windows::Win32::Graphics::Direct3D12::ID3D12Device;
use crate::types::*;

impl IDStorageFactoryExt for IDStorageFactory {
    fn new() -> Result<Self> {
        unsafe {
            DStorageGetFactory().or_else(|_| runtime_loaded::DStorageGetFactory())
        }
    }

    fn create_queue_with_device(
        &self,
        device: &ID3D12Device,
        desc: &DStorageQueueDesc
    ) -> Result<IDStorageQueue>
    {
        let desc = DSTORAGE_QUEUE_DESC {
            SourceType: desc.source_type.into(),
            Capacity: desc.capacity,
            Priority: desc.priority.into(),
            Name: desc.name.map(|n| PCSTR(n.as_ptr().cast())).unwrap_or_default(),
            Device: ManuallyDrop::new(Some(unsafe { transmute_copy(device) })),
        };

        unsafe {
            self.CreateQueue(&desc)
        }
    }

    fn create_queue(
        &self,
        desc: &DStorageQueueDesc
    ) -> Result<IDStorageQueue>
    {
        let desc = DSTORAGE_QUEUE_DESC {
            SourceType: desc.source_type.into(),
            Capacity: desc.capacity,
            Priority: desc.priority.into(),
            Name: desc.name.map(|n| PCSTR(n.as_ptr().cast())).unwrap_or_default(),
            Device: ManuallyDrop::new(None),
        };

        unsafe {
            self.CreateQueue(&desc)
        }
    }

    fn open_file(&self, path: impl AsRef<Path>) -> Result<IDStorageFile> {
        let path: HSTRING = path.as_ref().into();
        unsafe {
            self.OpenFile(&path)
        }
    }
}

pub trait IDStorageFactoryExt: Sized {
    fn new() -> Result<Self>;

    fn create_queue_with_device(
        &self,
        device: &ID3D12Device,
        desc: &DStorageQueueDesc
    ) -> Result<IDStorageQueue>;

    fn create_queue(
        &self,
        desc: &DStorageQueueDesc
    ) -> Result<IDStorageQueue>;

    fn open_file(&self, path: impl AsRef<Path>) -> Result<IDStorageFile>;
}
