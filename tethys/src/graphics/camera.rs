use crate::game::entity::Entity;
use crate::game::object::Planet;
use crate::graphics::{FreeTexture, Lighting, NEAR_DISTANCE, OPENGL_TO_WGPU_MATRIX, RENDER_DISTANCE, Renderer, ResourceType, SHADOW_TEXTURE_PIXELS, CommunicationBuffer, TextureType};
use crate::graphics::{Graphics, resource::UniformBuffer};
use crate::graphics::resource::Uniform;
use cgmath::{EuclideanSpace, InnerSpace, Matrix4, Point3, Quaternion, SquareMatrix, Vector3};

const N_BRIGHTNESS_SAMPLES: usize = 64;
const GAMMA: f32 = 0.4;
const BRIGHTNESS_CHANGE_SPEED: f32 = 1.;


#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct CameraUniform {
    view_proj: [[f32; 4]; 4],
    view_proj_inv: [[f32; 4]; 4],
    shadow_proj: [[f32; 4]; 4],
    info: [f32; 4],
}
impl Uniform for CameraUniform {
    const TYPE: ResourceType = ResourceType::Camera;
}
impl CameraUniform {
    fn new(view_proj: Matrix4<f32>, shadow_proj: Matrix4<f32>, info: [f32; 4]) -> Self {
        Self {
            view_proj: (OPENGL_TO_WGPU_MATRIX * view_proj).into(),
            view_proj_inv: (OPENGL_TO_WGPU_MATRIX * view_proj).invert().unwrap().into(),
            shadow_proj: (OPENGL_TO_WGPU_MATRIX * shadow_proj).into(),
            info,
        }
    }
}

pub struct Camera {
    pub pos: Vector3<f64>,
    pub theta: f32,
    pub phi: f32,
    pub fovy: f32,
    pub up: Vector3<f32>,
    pub ori: Quaternion<f32>,

    aspect: f32,

    buffer: UniformBuffer<CameraUniform>,
    pub(super) shadow_texture: FreeTexture,
    pub(super) shadow_texture_sampler: wgpu::Sampler,

    brightness: f32,
    brightness_buffer: CommunicationBuffer,
}

impl Camera {
    pub fn new(graphics: &Graphics) -> Self {
        let aspect = graphics.surface_config.width as f32 / graphics.surface_config.height as f32;
        let up = Vector3::new(0., 0., 1.);
        let buffer = UniformBuffer::new(graphics);
        let shadow_texture = FreeTexture::new(&graphics.device, (SHADOW_TEXTURE_PIXELS, SHADOW_TEXTURE_PIXELS), TextureType::Shadow);

        let shadow_texture_sampler = graphics.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        let size = graphics.window.inner_size();
        let brightness_buffer = CommunicationBuffer::new(graphics, size.width as usize, size.height as usize);

        Self {
            pos: Vector3::new(0., 0., 0.),
            theta: 1.57,
            phi: 3.14,
            up,
            fovy: 45., // Degrees
            
            aspect,

            buffer,
            shadow_texture,
            shadow_texture_sampler,
            ori: Quaternion::new(1., 0., 0., 0.),

            brightness: 1.,
            brightness_buffer,
        }
    }
    
    pub fn resize(&mut self, size: winit::dpi::PhysicalSize<u32>) {
        self.aspect = size.width as f32 / size.height as f32;
    }

    pub fn get_forward(&self) -> Vector3<f32> {
        self.ori * Vector3::new(
            self.theta.sin() * self.phi.cos(),
            self.theta.sin() * self.phi.sin(),
            self.theta.cos(),
        )
    }

    pub fn get_right(&self) -> Vector3<f32> {
        self.ori * Vector3::new(
            self.phi.sin(),
            -self.phi.cos(),
            0.,
        )
    }

    pub fn get_up(&self) -> Vector3<f32> {
        self.ori * Vector3::new(
            -self.theta.cos() * self.phi.cos(),
            -self.theta.cos() * self.phi.sin(),
            self.theta.sin(),
        )
    }

    pub fn update_buffer(&mut self, graphics: &Graphics, lighting: &Lighting) {
        // Update brightness
        let mut brightness = self.brightness_buffer.iter(graphics).fold(0., |a, c| a + c[0] as f32 + c[1] as f32 + c[2] as f32);
        brightness /= 256. * 3. * self.brightness_buffer.n_pixels as f32;
        brightness /= GAMMA;
        
        self.brightness += brightness * (brightness - self.brightness) * BRIGHTNESS_CHANGE_SPEED;
        self.brightness = self.brightness.clamp(0.01, 3.);

        // Get the MVP
        let view = cgmath::Matrix4::look_at_rh(
            Point3::new(0., 0., 0.),
            Point3::from_vec(self.get_forward()),
            self.get_up()
        );
        let proj = cgmath::perspective(cgmath::Deg(self.fovy), self.aspect, NEAR_DISTANCE, RENDER_DISTANCE);
        let view_proj = proj * view;

        let rel_pos = (lighting.pos - self.pos).cast().unwrap().normalize();
        let view = cgmath::Matrix4::look_at_rh(
            Point3::from_vec(rel_pos.normalize()),
            Point3::new(0., 0., 0.),
            self.get_up()
        );
        let proj = cgmath::ortho(-10., 10., -10., 10., -1000., 1000.);
        let shadow_view_proj = proj * view;

        // Make the uniform
        let info = [self.brightness / GAMMA, 1., 1., 1.];
        let uniform = CameraUniform::new(view_proj, shadow_view_proj, info);
        self.buffer.write(graphics, uniform);
    }

    pub fn bind(&self, renderer: &mut Renderer) {
        self.buffer.bind(renderer);
    }
    
    pub(crate) fn update(&mut self, player: &Entity, my_planet: Option<&Planet>, lighting: &Lighting, motion: (f32, f32)) {
        self.pos = player.body.pos + player.body.ori * Vector3::unit_z() * 1.0;
        self.phi -= motion.0;
        self.theta += motion.1;
        self.theta = self.theta.clamp(0.0001, 3.1415);
        self.ori = player.body.ori.cast().unwrap();
    }

    pub fn update_brightness(&mut self, renderer: &mut Renderer) {
        self.brightness_buffer.copy_from_texture(renderer, &renderer.surface_texture);
    }
}