use crate::graphics::{Renderer, Vertex};

use super::*;
use bytemuck::NoUninit;
use wgpu::util::DeviceExt;

// TODO implement destroying unused resources if it's not already done
pub struct UniformBuffer<T: Uniform> {
    pub(in crate::graphics) buffer: wgpu::Buffer,
    bind_group: Option<wgpu::BindGroup>,
    phantom_data: PhantomData<T>
}

pub struct StorageBuffer {
    pub(in crate::graphics) buffer: wgpu::Buffer,
}

pub struct CommunicationBuffer {
    pub(in crate::graphics) buffer: wgpu::Buffer,
    unpadded_width: usize,
    padded_width: usize,
    height: usize,
    pub n_pixels: usize,
}
pub struct CommunicationBufferIter<'a> {
    buffer: &'a CommunicationBuffer,
    view: Option<wgpu::BufferView<'a>>,
    x: usize,
    y: usize,
}

pub struct VertexBuffer<V: Vertex> {
    pub(in crate::graphics) buffer: wgpu::Buffer,
    phantom: PhantomData<V>
}

pub struct IndexBuffer {
    pub(in crate::graphics) buffer: wgpu::Buffer,
}

impl<T: Uniform> UniformBuffer<T> {
    pub fn new(graphics: &Graphics) -> Self {
        let data = [T::zeroed()];
        let descriptor = wgpu::util::BufferInitDescriptor {
            label: Some("Uniform Buffer"),
            contents: bytemuck::cast_slice(&data),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        };
        let buffer = graphics.device.create_buffer_init(&descriptor);

        let layout = &graphics.get_layout(T::TYPE);

        // Create the bind group if the uniform type is buffer only.
        let bind_group = match T::TYPE {
            ResourceType::Camera | ResourceType::Lighting | ResourceType::Model => Some(
                graphics.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    layout, 
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    }],
                    label: None,
                })
            ),
            ResourceType::Post => None,
            _ => unreachable!()
        };

        Self {
            buffer,
            bind_group,
            phantom_data: PhantomData {}
        }
    }

    pub fn write(&self, graphics: &Graphics, data: T) {
        graphics.queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&[data]));
    }

    pub fn copy_from_storage_buffer(&self, renderer: &mut Renderer, storage_buffer: &StorageBuffer, offset: u64) {
        renderer.encoder().copy_buffer_to_buffer(&storage_buffer.buffer, offset, &self.buffer, 0, std::mem::size_of::<T>() as u64);
    }

    pub fn bind(&self, renderer: &mut Renderer) {
        if let Some(bind_group) = &self.bind_group {
            let group = renderer.get_group(T::TYPE);
            renderer.render_pass.as_mut().unwrap().set_bind_group(group, bind_group, &[]);
        }
    }
}

impl StorageBuffer {
    pub fn new(graphics: &Graphics, size: usize) -> Self {
        let descriptor = wgpu::util::BufferInitDescriptor {
            label: Some("Storage Buffer"),
            contents: &vec![0; size],
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        };
        let buffer = graphics.device.create_buffer_init(&descriptor);

        Self {
            buffer,
        }
    }

    pub fn write<T: NoUninit>(&self, graphics: &Graphics, data: &[T]) {
        graphics.queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(data));
    }

    pub fn write_offset<T: NoUninit>(&self, graphics: &Graphics, data: &[T], offset: u64) {
        graphics.queue.write_buffer(&self.buffer, offset, bytemuck::cast_slice(data));
    }
}

impl CommunicationBuffer {
    pub fn new(graphics: &Graphics, width: usize, height: usize) -> Self {
        let unpadded_width = width * 4;
        let padded_width = (unpadded_width as f32 / wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as f32).ceil() as usize * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
        let descriptor = wgpu::BufferDescriptor {
            label: Some("Storage Buffer"),
            size: (padded_width * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        };
        let buffer = graphics.device.create_buffer(&descriptor);

        Self {
            unpadded_width,
            padded_width,
            height: height,
            buffer,
            n_pixels: unpadded_width*height
        }
    }

    pub fn copy_from_texture(&self, renderer: &mut Renderer, texture: &wgpu::Texture) {
        renderer.encoder().copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &renderer.surface_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &self.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.padded_width as u32),
                    rows_per_image: Some(self.height as u32),
                },
            },
            renderer.surface_texture.size(),
        );
    }

    pub fn iter<'a>(&'a self, graphics: &Graphics) -> CommunicationBufferIter<'a> {
        let slice = self.buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |result| result.unwrap());
        graphics.device.poll(wgpu::PollType::Wait).unwrap();
        CommunicationBufferIter {
            buffer: self,
            view: Some(slice.get_mapped_range()),
            x: 0,
            y: 0,
        }
    }
}

impl<'a> Iterator for CommunicationBufferIter<'a> {
    type Item = [u8; 4];
    fn next(&mut self) -> Option<Self::Item> {
        if self.x >= self.buffer.unpadded_width as usize {
            self.x = 0;
            self.y += 1;
        }
        if self.y >= self.buffer.height as usize {
            return None;
        }
        let index = self.x + self.y * self.buffer.padded_width as usize;
        self.x += 4;
        let view = self.view.as_ref().unwrap();
        Some([view[index+0], view[index+1], view[index+2], view[index+3]])
    }
}
impl<'a> Drop for CommunicationBufferIter<'a> {
    fn drop(&mut self) {
        self.view.take();
        self.buffer.buffer.unmap();
    }
}

impl<V: Vertex> VertexBuffer<V> {
    pub fn new(graphics: &Graphics, n_vertices: usize) -> Self {
        let descriptor = wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: &vec![0; n_vertices*std::mem::size_of::<V>()],
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        };
        let buffer = graphics.device.create_buffer_init(&descriptor);

        Self {
            buffer,
            phantom: PhantomData {},
        }
    }

    pub fn write<T: NoUninit>(&self, graphics: &Graphics, data: Vec<T>) {
        graphics.queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&data));
    }
    
    pub fn bind(&self, renderer: &mut Renderer) {
        let render_pass = renderer.render_pass.as_mut().unwrap();
        render_pass.set_vertex_buffer(0, self.buffer.slice(..));
    }
}

impl IndexBuffer {
    pub fn new(graphics: &Graphics, size: usize) -> Self {
        let descriptor = wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: &vec![0; size * std::mem::size_of::<u16>()],
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        };
        let buffer = graphics.device.create_buffer_init(&descriptor);

        Self {
            buffer,
        }
    }

    pub fn write(&self, graphics: &Graphics, data: Vec<u16>) {
        graphics.queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&data));
    }

    pub fn bind(&self, renderer: &mut Renderer) {
        let render_pass = renderer.render_pass.as_mut().unwrap();
        render_pass.set_index_buffer(self.buffer.slice(..), wgpu::IndexFormat::Uint16);
    }
}