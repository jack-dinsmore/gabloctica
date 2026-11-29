use cgmath::{InnerSpace, Vector3};
use crate::game::object::Planet;
use crate::graphics::{Camera, Graphics, Renderer, ResourceType};
use crate::graphics::resource::{UniformBuffer, Uniform};


#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct LightUniform {
    pos: [f32; 4],
}
impl Uniform for LightUniform {
    const TYPE: ResourceType = ResourceType::Lighting;
}


pub struct Lighting {
    pub pos: Vector3<f64>,
    buffer: UniformBuffer<LightUniform>,
}

impl Lighting {
    pub fn new(graphics: &Graphics) -> Self {
        let pos = Vector3::new(900., 300., 900.);
        let buffer = UniformBuffer::new(graphics);
        Self {
            pos,
            buffer,
        }
    }

    pub fn update_buffer(&self, graphics: &Graphics, camera: &Camera) {
        let shifted_pos = (self.pos - camera.pos).cast().unwrap();
        let uniform = LightUniform {
            pos: [shifted_pos.x, shifted_pos.y, shifted_pos.z, 0.],
        };
        self.buffer.write(graphics, uniform);
    }

    pub fn bind(&self, renderer: &mut Renderer) {
        self.buffer.bind(renderer);
    }
    
    pub fn update(&mut self, planets: &[Planet], camera: &Camera) {
        let mut highest_flux = 0.;
        for planet in planets {
            if !planet.is_star {continue;}
            let flux = planet.sun_lum / (camera.pos - planet.object.body.pos).magnitude2() as f32;
            if flux > highest_flux {
                highest_flux = flux;
                self.pos = planet.object.body.pos.cast().unwrap();
            }
        }
    }
}
