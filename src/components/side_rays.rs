use eframe::egui::{self, Rect};
use eframe::egui_wgpu::{self, CallbackResources, CallbackTrait, ScreenDescriptor, wgpu};

const SHADER_WGSL: &str = r#"
struct Uniforms {
    time: f32,
    width: f32,
    height: f32,
    is_light: f32,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(positions[idx], 0.0, 1.0);
}

fn ray_strength(
    ray_source: vec2<f32>,
    ray_ref_dir: vec2<f32>,
    coord: vec2<f32>,
    seed_a: f32,
    seed_b: f32,
    speed: f32,
    res_x: f32,
) -> f32 {
    let source_to_coord = coord - ray_source;
    let dist = length(source_to_coord);
    let cos_angle = dot(normalize(source_to_coord), ray_ref_dir);
    let wave = clamp(
        (0.45 + 0.15 * sin(cos_angle * seed_a + u.time * speed)) +
        (0.30 + 0.20 * cos(-cos_angle * seed_b + u.time * speed)),
        0.0,
        1.0,
    );
    return wave * clamp((res_x - dist) / res_x, 0.5, 1.0);
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = vec2<f32>(u.width, u.height);
    let uv = pos.xy / max(res, vec2<f32>(1.0));

    let grad_inner = mix(vec3<f32>(0.0510, 0.0706, 0.1098), vec3<f32>(0.9098, 0.9294, 0.9529), u.is_light);
    let grad_mid   = mix(vec3<f32>(0.0314, 0.0392, 0.0588), vec3<f32>(0.8196, 0.8549, 0.8980), u.is_light);
    let grad_outer = mix(vec3<f32>(0.0196, 0.0235, 0.0353), vec3<f32>(0.7490, 0.7882, 0.8392), u.is_light);
    let rel_uv = (uv - vec2<f32>(0.5, 0.3)) * vec2<f32>(1.0, 1.0 / 0.85);
    let g = clamp(length(rel_uv) * 1.45, 0.0, 1.0);
    var base = mix(grad_inner, grad_mid, clamp(g / 0.65, 0.0, 1.0));
    base = mix(base, grad_outer, clamp((g - 0.65) / 0.35, 0.0, 1.0));

    let speed = 2.5;
    let ray_color_1 = vec3<f32>(0.9176, 0.7020, 0.0314);
    let ray_color_2 = vec3<f32>(0.5882, 0.7843, 1.0000);
    let intensity = 2.0;
    let spread = 2.0;
    let saturation = 1.5;
    let blend = 0.75;
    let falloff = 1.6;
    let opacity = 0.6;

    let coord = pos.xy;
    let ray_pos = vec2<f32>(res.x * 1.1, -0.5 * res.y);

    let half_spread = spread * 0.275;
    let ref_dir_1 = normalize(vec2<f32>(cos(0.785398 + half_spread), sin(0.785398 + half_spread)));
    let ref_dir_2 = normalize(vec2<f32>(cos(0.785398 - half_spread), sin(0.785398 - half_spread)));

    let s1 = ray_strength(ray_pos, ref_dir_1, coord, 36.2214, 21.11349, speed, res.x);
    let s2 = ray_strength(ray_pos, ref_dir_2, coord, 22.3991, 18.0234, speed * 0.2, res.x);

    var ray_rgb = ray_color_1 * s1 * (1.0 - blend) * 0.9 + ray_color_2 * s2 * blend * 0.9;

    let dist_to_light = length(coord - ray_pos) / max(res.y, 1.0);
    let brightness = intensity * 0.4 / pow(max(dist_to_light, 0.001), falloff);
    ray_rgb *= brightness;

    let gray = dot(ray_rgb, vec3<f32>(0.299, 0.587, 0.114));
    ray_rgb = mix(vec3<f32>(gray), ray_rgb, saturation);

    let ray_a = clamp(max(ray_rgb.r, max(ray_rgb.g, ray_rgb.b)) * opacity * (1.0 - 0.65 * u.is_light), 0.0, 1.0);
    let final_rgb = base * (1.0 - ray_a) + clamp(ray_rgb, vec3<f32>(0.0), vec3<f32>(1.0)) * ray_a;
    return vec4<f32>(final_rgb, 1.0);
}
"#;

struct SideRaysResources {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    uniform_buffer: wgpu::Buffer,
}

pub fn init(render_state: &egui_wgpu::RenderState) {
    let device = &render_state.device;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("keybox_side_rays_shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER_WGSL.into()),
    });

    let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("keybox_side_rays_uniforms"),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("keybox_side_rays_bgl"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("keybox_side_rays_bg"),
        layout: &bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform_buffer.as_entire_binding(),
        }],
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("keybox_side_rays_pl"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
    });

    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("keybox_side_rays_pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(render_state.target_format.into())],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });

    render_state
        .renderer
        .write()
        .callback_resources
        .insert(SideRaysResources {
            pipeline,
            bind_group,
            uniform_buffer,
        });
}

struct SideRaysCallback {
    time: f32,
    size: [f32; 2],
    is_light: f32,
}

impl CallbackTrait for SideRaysCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = resources.get::<SideRaysResources>() {
            let mut data = [0u8; 16];
            data[0..4].copy_from_slice(&self.time.to_ne_bytes());
            data[4..8].copy_from_slice(&self.size[0].to_ne_bytes());
            data[8..12].copy_from_slice(&self.size[1].to_ne_bytes());
            data[12..16].copy_from_slice(&self.is_light.to_ne_bytes());
            queue.write_buffer(&res.uniform_buffer, 0, &data);
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(res) = resources.get::<SideRaysResources>() {
            render_pass.set_pipeline(&res.pipeline);
            render_pass.set_bind_group(0, &res.bind_group, &[]);
            render_pass.draw(0..3, 0..1);
        }
    }
}

pub fn paint(ui: &egui::Ui, rect: Rect) {
    let time = ui.input(|i| i.time) as f32;
    let ppp = ui.ctx().pixels_per_point();
    let size = [rect.width() * ppp, rect.height() * ppp];
    let is_light = if crate::theme::is_light() { 1.0 } else { 0.0 };
    ui.painter().add(egui_wgpu::Callback::new_paint_callback(
        rect,
        SideRaysCallback {
            time,
            size,
            is_light,
        },
    ));
    ui.ctx().request_repaint();
}
