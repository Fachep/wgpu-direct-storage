use direct_storage::IDStorageQueue;
use windows::Win32::Graphics::Direct3D12::ID3D12Fence;
use crate::types::{DStorageQueueInfo, DStorageRequest};

pub trait IDStorageQueueExt: Sized {
    fn close(self);
    fn submit(&self);
    fn query(&'_ self) -> DStorageQueueInfo<'_>;
    fn enqueue_request(&self, request: &mut DStorageRequest);
    fn enqueue_signal(&self, fence: &ID3D12Fence, value: u64);
}

impl IDStorageQueueExt for IDStorageQueue {
    fn close(self) {
        unsafe { self.Close() }
    }

    fn submit(&self) {
        unsafe { self.Submit() }
    }

    fn query(&'_ self) -> DStorageQueueInfo<'_> {
        unsafe { self.Query() }.into()
    }

    fn enqueue_request(&self, request: &mut DStorageRequest) {
        let request = request.into();
        unsafe { self.EnqueueRequest(&request) }
    }

    fn enqueue_signal(&self, fence: &ID3D12Fence, value: u64) {
        unsafe { self.EnqueueSignal(fence, value) }
    }
}