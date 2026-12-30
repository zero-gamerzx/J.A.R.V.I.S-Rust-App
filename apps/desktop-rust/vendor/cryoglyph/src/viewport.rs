use crate::{Cache, Params, Resolution};

use wgpu::{BindGroup, Buffer, BufferDescriptor, BufferUsages, Device, Queue};

use std::mem;
use std::slice;

#[derive(Debug)]
pub struct Viewport {
    device: Device,
    uploads: wgpu::util::StagingBelt,
    params: Params,
    params_buffer: Buffer,
    pub(crate) bind_group: BindGroup,
}

impl Viewport {
    pub fn new(device: &Device, cache: &Cache) -> Self {
        let params = Params {
            screen_resolution: Resolution {
                width: 0,
                height: 0,
            },
            _pad: [0, 0],
        };

        let params_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("glyphon params"),
            size: mem::size_of::<Params>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group = cache.create_uniforms_bind_group(device, &params_buffer);

        Self {
            device: device.clone(),
            uploads: wgpu::util::StagingBelt::new(64),
            params,
            params_buffer,
            bind_group,
        }
    }

    pub fn update(&mut self, queue: &Queue, resolution: Resolution) {
        if self.params.screen_resolution != resolution {
            self.params.screen_resolution = resolution;

            // Direct queue writes retained one native allocation per viewport
            // resize on Intel DX12. Recycle staging chunks as in the HUD.
            let mut encoder = self.device.create_command_encoder(&Default::default());
            // SAFETY: Params is the same initialized, padded uniform used by
            // the shader. The copy completes before the borrow ends.
            self.uploads
                .write_buffer(
                    &mut encoder,
                    &self.params_buffer,
                    0,
                    wgpu::BufferSize::new(mem::size_of::<Params>() as u64).unwrap(),
                    &self.device,
                )
                .copy_from_slice(unsafe {
                    slice::from_raw_parts(
                        &self.params as *const Params as *const u8,
                        mem::size_of::<Params>(),
                    )
                });
            self.uploads.finish();
            queue.submit([encoder.finish()]);
            self.uploads.recall();
        }
    }

    pub fn resolution(&self) -> Resolution {
        self.params.screen_resolution
    }
}
