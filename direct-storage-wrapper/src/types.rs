use std::ffi::CStr;
use std::mem::{transmute, transmute_copy, ManuallyDrop};
pub use direct_storage::*;
use windows::core::PCSTR;
use windows::Win32::Graphics::Direct3D12::{ID3D12Device, ID3D12Resource, D3D12_BOX, D3D12_TILED_RESOURCE_COORDINATE, D3D12_TILE_REGION_SIZE};

macro_rules! impl_enum_convert {
    ($E:path => $S:path) => {
        impl ::core::convert::From<$E> for $S {
            fn from(value: $E) -> $S {
                $S(value as _)
            }
        }

        impl ::core::convert::From<$S> for $E {
            fn from(value: $S) -> $E {
                unsafe { ::core::mem::transmute(value.0) }
            }
        }
    };
}

#[repr(u64)]
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum DStorageRequestSourceType {
    #[default]
    File = DSTORAGE_REQUEST_SOURCE_FILE.0,
    Memory = DSTORAGE_REQUEST_SOURCE_MEMORY.0,
}

impl_enum_convert!(DStorageRequestSourceType => DSTORAGE_REQUEST_SOURCE_TYPE);

#[repr(u64)]
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum DStorageRequestDestinationType {
    #[default]
    Memory = DSTORAGE_REQUEST_DESTINATION_MEMORY.0,
    Buffer = DSTORAGE_REQUEST_DESTINATION_BUFFER.0,
    TextureRegion = DSTORAGE_REQUEST_DESTINATION_TEXTURE_REGION.0,
    MultipleSubResources = DSTORAGE_REQUEST_DESTINATION_MULTIPLE_SUBRESOURCES.0,
    Tiles = DSTORAGE_REQUEST_DESTINATION_TILES.0,
    MultipleSubResourcesRange = DSTORAGE_REQUEST_DESTINATION_MULTIPLE_SUBRESOURCES_RANGE.0,
}

impl_enum_convert!(DStorageRequestDestinationType => DSTORAGE_REQUEST_DESTINATION_TYPE);

#[repr(i8)]
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum DStoragePriority {
    Low = DSTORAGE_PRIORITY_LOW.0,
    #[default]
    Normal = DSTORAGE_PRIORITY_NORMAL.0,
    High = DSTORAGE_PRIORITY_HIGH.0,
    Realtime = DSTORAGE_PRIORITY_REALTIME.0,
    Count = DSTORAGE_PRIORITY_COUNT.0,
}

impl_enum_convert!(DStoragePriority => DSTORAGE_PRIORITY);

impl DStoragePriority {
    pub const FIRST: DStoragePriority = unsafe { transmute(DSTORAGE_PRIORITY_FIRST.0) };
    pub const LAST: DStoragePriority = unsafe { transmute(DSTORAGE_PRIORITY_LAST.0) };
}

#[repr(u8)]
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum DStorageCompressionFormat {
    #[default]
    None = DSTORAGE_COMPRESSION_FORMAT_NONE.0,
    GDeflate = DSTORAGE_COMPRESSION_FORMAT_GDEFLATE.0,
}

impl_enum_convert!(DStorageCompressionFormat => DSTORAGE_COMPRESSION_FORMAT);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DStorageQueueDesc
{
    pub source_type: DStorageRequestSourceType,
    pub capacity: u16,
    pub priority: DStoragePriority,
    pub name: Option<&'static CStr>,
}

impl Default for DStorageQueueDesc {
    fn default() -> Self {
        DStorageQueueDesc {
            source_type: Default::default(),
            priority: Default::default(),
            name: None,
            capacity: DSTORAGE_MAX_QUEUE_CAPACITY as _,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub struct DStorageQueueInfo<'d> {
    pub desc: DStorageQueueDesc,
    pub empty_slot_count: u16,
    pub request_count_util_auto_submit: u16,
    pub device: Option<&'d ID3D12Device>,
}

impl<'d> From<DSTORAGE_QUEUE_INFO> for DStorageQueueInfo<'d> {
    fn from(value: DSTORAGE_QUEUE_INFO) -> Self {
        DStorageQueueInfo {
            desc: DStorageQueueDesc {
                source_type: value.Desc.SourceType.into(),
                capacity: value.Desc.Capacity,
                priority: value.Desc.Priority.into(),
                name: if value.Desc.Name.is_null() {
                    None
                } else {
                    Some(unsafe { CStr::from_ptr(value.Desc.Name.as_ptr().cast()) })
                },
            },
            device: unsafe { transmute(value.Desc.Device) },
            empty_slot_count: value.EmptySlotCount,
            request_count_util_auto_submit: value.RequestCountUntilAutoSubmit,
        }
    }
}

#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DStorageSource<'s> {
    Memory {
        source: &'s [u8],
    },
    File {
        source: &'s IDStorageFile,
        offset: u64,
        size: u32,
    }
}

impl Default for DStorageSource<'_> {
    fn default() -> Self {
        Self::Memory {
            source: &[],
        }
    }
}

impl From<&DStorageSource<'_>> for DStorageRequestSourceType {
    fn from(value: &DStorageSource) -> Self {
        match value {
            DStorageSource::Memory { .. } => Self::Memory,
            DStorageSource::File { .. } => Self::File,
            _ => unimplemented!(),
        }
    }
}

impl From<&DStorageSource<'_>> for DSTORAGE_REQUEST_SOURCE_TYPE {
    fn from(value: &DStorageSource<'_>) -> Self {
        DStorageRequestSourceType::from(value).into()
    }
}

impl From<&DStorageSource<'_>> for DSTORAGE_SOURCE {
    fn from(value: &DStorageSource<'_>) -> Self {
        match value {
            DStorageSource::Memory { source } => DSTORAGE_SOURCE {
                Memory: DSTORAGE_SOURCE_MEMORY {
                    Source: source.as_ptr().cast(),
                    Size: source.len() as u32,
                }
            },
            &DStorageSource::File { source, offset, size } => DSTORAGE_SOURCE {
                File: ManuallyDrop::new(DSTORAGE_SOURCE_FILE {
                    Source: ManuallyDrop::new(unsafe {
                        transmute_copy(source)
                    }),
                    Offset: offset,
                    Size: size,
                })
            },
            _ => unimplemented!(),
        }
    }
}

#[non_exhaustive]
#[derive(Debug, PartialEq)]
pub enum DStorageDestination<'d> {
    Memory {
        buffer: &'d mut [u8],
    },
    Buffer {
        resource: Option<&'d ID3D12Resource>,
        offset: u64,
        size: u32,
    },
    Texture {
        resource: Option<&'d ID3D12Resource>,
        sub_resource_index: u32,
        region: D3D12_BOX,
    },
    MultipleSubResources {
        resource: Option<&'d ID3D12Resource>,
        first_sub_resource: u32,
    },
    Tiles {
        resource: Option<&'d ID3D12Resource>,
        tiled_region_start_coordinate: D3D12_TILED_RESOURCE_COORDINATE,
        tiled_region_size: D3D12_TILE_REGION_SIZE,
    },
    MultipleSubResourcesRange {
        resource: Option<&'d ID3D12Resource>,
        first_sub_resource: u32,
        num_sub_resources: u32,
    },
}

impl Default for DStorageDestination<'_> {
    fn default() -> Self {
        Self::Memory {
            buffer: &mut [],
        }
    }
}

impl Clone for DStorageDestination<'_> {
    fn clone(&self) -> Self {
        // # SAFETY: TODO
        unsafe { transmute_copy(self) }
    }
}

impl From<&DStorageDestination<'_>> for DStorageRequestDestinationType {
    fn from(value: &DStorageDestination) -> Self {
        match value {
            DStorageDestination::Memory { .. } => Self::Memory,
            DStorageDestination::Buffer { .. } => Self::Buffer,
            DStorageDestination::Texture { .. } => Self::TextureRegion,
            DStorageDestination::MultipleSubResources { .. } => Self::MultipleSubResources,
            DStorageDestination::Tiles { .. } => Self::Tiles,
            DStorageDestination::MultipleSubResourcesRange { .. } => Self::MultipleSubResourcesRange,
            _ => unimplemented!(),
        }
    }
}

impl From<&DStorageDestination<'_>> for DSTORAGE_REQUEST_DESTINATION_TYPE {
    fn from(value: &DStorageDestination<'_>) -> Self {
        DStorageRequestDestinationType::from(value).into()
    }
}

impl From<&mut DStorageDestination<'_>> for DSTORAGE_DESTINATION {
    fn from(value: &mut DStorageDestination<'_>) -> Self {
        match value {
            DStorageDestination::Memory { buffer } => DSTORAGE_DESTINATION {
                Memory: DSTORAGE_DESTINATION_MEMORY {
                    Buffer: buffer.as_mut_ptr().cast(),
                    Size: buffer.len() as u32,
                }
            },
            &mut DStorageDestination::Buffer { resource, offset, size } => DSTORAGE_DESTINATION {
                Buffer: ManuallyDrop::new(DSTORAGE_DESTINATION_BUFFER {
                    Resource: ManuallyDrop::new(resource.map(|r| unsafe { transmute_copy(r) })),
                    Offset: offset,
                    Size: size,
                })
            },
            &mut DStorageDestination::Texture { resource, sub_resource_index, region } => DSTORAGE_DESTINATION {
                Texture: ManuallyDrop::new(DSTORAGE_DESTINATION_TEXTURE_REGION {
                    Resource: ManuallyDrop::new(resource.map(|r| unsafe { transmute_copy(r) })),
                    SubresourceIndex: sub_resource_index,
                    Region: region,
                })
            },
            &mut DStorageDestination::MultipleSubResources { resource, first_sub_resource } => DSTORAGE_DESTINATION {
                MultipleSubresources: ManuallyDrop::new(DSTORAGE_DESTINATION_MULTIPLE_SUBRESOURCES {
                    Resource: ManuallyDrop::new(resource.map(|r| unsafe { transmute_copy(r) })),
                    FirstSubresource: first_sub_resource,
                })
            },
            &mut DStorageDestination::Tiles { resource, tiled_region_start_coordinate, tiled_region_size } => DSTORAGE_DESTINATION {
                Tiles: ManuallyDrop::new(DSTORAGE_DESTINATION_TILES {
                    Resource: ManuallyDrop::new(resource.map(|r| unsafe { transmute_copy(r) })),
                    TiledRegionStartCoordinate: tiled_region_start_coordinate,
                    TileRegionSize: tiled_region_size,
                })
            },
            &mut DStorageDestination::MultipleSubResourcesRange { resource, first_sub_resource, num_sub_resources } => DSTORAGE_DESTINATION {
                MultipleSubresourcesRange: ManuallyDrop::new(DSTORAGE_DESTINATION_MULTIPLE_SUBRESOURCES_RANGE {
                    Resource: ManuallyDrop::new(resource.map(|r| unsafe { transmute_copy(r) })),
                    FirstSubresource: first_sub_resource,
                    NumSubresources: num_sub_resources,
                })
            },
            _ => unimplemented!(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DStorageRequest<'s, 'd> {
    pub source: DStorageSource<'s>,
    pub destination: DStorageDestination<'d>,
    pub compression_format: DStorageCompressionFormat,
    pub uncompressed_size: u32,
    pub cancellation_tag: u64,
    pub name: Option<&'static CStr>,
}

impl From<&mut DStorageRequest<'_, '_>> for DSTORAGE_REQUEST {
    fn from(value: &mut DStorageRequest) -> Self {
        let source_type = (&value.source).into();
        let destination_type = (&value.destination).into();
        let uncompressed_size = if let DStorageCompressionFormat::None = value.compression_format {
            0
        } else {
            value.uncompressed_size
        };
        DSTORAGE_REQUEST {
            Options: {
                let mut options = DSTORAGE_REQUEST_OPTIONS::default();
                options.set_SourceType(source_type);
                options.set_DestinationType(destination_type);
                options.set_CompressionFormat(value.compression_format.into());
                options
            },
            Source: (&value.source).into(),
            Destination: (&mut value.destination).into(),
            UncompressedSize: uncompressed_size,
            CancellationTag: value.cancellation_tag,
            Name: value.name.map(|n| PCSTR(n.as_ptr().cast())).unwrap_or_default(),
        }
    }
}
