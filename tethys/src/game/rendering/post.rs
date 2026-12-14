use bytemuck::Zeroable;
use wesl_core::include_wesl;
use crate::game::object::Planet;
use crate::graphics::{Camera, Graphics, GridTexture, Lighting, NEAR_DISTANCE, PostRenderer, PostVertex, RENDER_DISTANCE, RenderTarget, Renderer, ResourceType, Shader};
use crate::graphics::{UniformBuffer, Uniform};

const N_PLANETS: usize = 8;

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, Zeroable)]
struct PostUniform {
    viewport: [f32; 4],
    planet_model_inv: [[[f32; 4]; 4]; N_PLANETS],
    fog: [[f32; 4]; N_PLANETS],
    emission: [[f32; 4]; N_PLANETS],
}
impl Uniform for PostUniform {
    const TYPE: ResourceType = ResourceType::Post;
}


pub struct PostProcessor {
    shader: Shader,
    post: PostRenderer,
    buffer: UniformBuffer<PostUniform>,
    uniform: PostUniform,
}

impl PostProcessor {
    pub fn new(graphics: &mut Graphics, camera: &Camera) -> Self {
        let shader = Shader::new::<PostVertex>(graphics, include_wesl!("post"), vec![
            ResourceType::Post,
            ResourceType::Camera,
            ResourceType::Lighting,
            ResourceType::Texture,
        ], RenderTarget::Screen);

        let size = graphics.window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);
        let mut uniform = PostUniform::zeroed();
        uniform.viewport = [width as f32, height as f32, NEAR_DISTANCE, RENDER_DISTANCE];
        let buffer = UniformBuffer::new(graphics);

        let post = PostRenderer::new(graphics, &buffer);

        Self {
            shader,
            uniform,
            buffer,
            post
        }
    }

    pub fn update_buffer(&mut self, graphics: &Graphics, camera: &Camera, planets: &[&Planet]) {
        for i in 0..N_PLANETS {
            self.uniform.fog[i][3] = -1.;
        }

        let mut insertions = Vec::new();
        for p in planets {
            if let Some(x) = p.get_post_params(camera) {
                insertions.push(x);
            }
        }

        for (j, (planet_model_inv, fog, emission)) in insertions.into_iter().rev().enumerate() {
            self.uniform.planet_model_inv[j] = planet_model_inv;
            self.uniform.fog[j] = fog;
            self.uniform.emission[j] = emission;
        }
        self.buffer.write(graphics, self.uniform);
    }

    pub fn render(&self, renderer: &mut Renderer, camera: &Camera, lighting: &Lighting, texture: &GridTexture) {
        renderer.start_post();
        self.shader.bind(renderer);
        camera.bind(renderer);
        lighting.bind(renderer);
        texture.bind(renderer, 1);
        self.post.bind(renderer);
        renderer.stop_post();
    }
}