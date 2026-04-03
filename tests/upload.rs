use wgpu::Backends;
use wgpu::hal::Device;
use windows::Win32::Graphics::Direct3D12::{D3D12_HEAP_PROPERTIES, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_BUFFER, D3D12_RESOURCE_STATE_COMMON, D3D12_TEXTURE_LAYOUT_ROW_MAJOR};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC};
use direct_storage_wrapper::*;

type Api = wgpu::hal::dx12::Api;

fn align_to(value: usize, alignment: usize) -> usize {
    (value + alignment - 1) / alignment * alignment
}

#[test]
fn upload() {
    unsafe {
        pollster::block_on(async {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: Backends::DX12,
                flags: Default::default(),
                memory_budget_thresholds: Default::default(),
                backend_options: Default::default(),
                display: None,
            });
            let adapter = instance.request_adapter(&Default::default()).await.unwrap();
            let (device, queue) = adapter.request_device(&Default::default()).await.unwrap();
            let dx12device = device.as_hal::<Api>().unwrap();
            let dstorage_factory = IDStorageFactory::new().unwrap();
            let dstorage_queue = dstorage_factory.create_queue_with_device(dx12device.raw_device(), &DStorageQueueDesc {
                source_type: DStorageRequestSourceType::File,
                ..Default::default()
            }).unwrap();

            let file = dstorage_factory.open_file("tests/upload.rs").unwrap();
            let info = file.get_file_information().unwrap();
            let file_size = info.nFileSizeLow as usize;
            let file_size_aligned = align_to(file_size, 256);

            let mut resource = None;

            dx12device.raw_device().CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES {
                    Type: D3D12_HEAP_TYPE_DEFAULT,
                    ..Default::default()
                },
                Default::default(),
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: file_size_aligned as _,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    Format: DXGI_FORMAT_UNKNOWN,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    ..Default::default()
                },
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut resource,
            ).unwrap();

            let resource = resource.unwrap();

            let mut request = DStorageRequest {
                source: DStorageSource::File {
                    source: &file,
                    offset: 0,
                    size: file_size as u32,
                },
                destination: DStorageDestination::Buffer {
                    resource: Some(&resource),
                    offset: 0,
                    size: file_size as u32,
                },
                ..Default::default()
            };
            dstorage_queue.enqueue_request(&mut request);
            let fence = dx12device.create_fence().unwrap();
            dstorage_queue.enqueue_signal(fence.raw_fence(), 1);

            let dx12buffer = <Api as wgpu::hal::Api>::Device::buffer_from_raw(resource, file_size as _);
            let source_buffer = device.create_buffer_from_hal::<Api>(dx12buffer, &wgpu::BufferDescriptor {
                label: None,
                size: file_size_aligned as _,
                usage: wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            });
            let target_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: file_size_aligned as _,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });

            let cmd = {
                let mut cmd = device.create_command_encoder(&Default::default());
                cmd.copy_buffer_to_buffer(&source_buffer, 0, &target_buffer, 0, Some(file_size_aligned as _));
                cmd.map_buffer_on_submit(&target_buffer, wgpu::MapMode::Read, .., |r|r.unwrap());
                cmd.finish()
            };

            dstorage_queue.submit();
            dx12device.wait(&fence, 1, None).unwrap();
            queue.submit([cmd]);
            device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            println!("{}", String::from_utf8(target_buffer.get_mapped_range(..).to_vec()).unwrap())
        })
    }
}