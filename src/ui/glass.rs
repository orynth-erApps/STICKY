use eframe::{
    egui::{self, Color32, PaintCallback, PaintCallbackInfo, Pos2, Rect, Shape},
    egui_glow::{CallbackFn, Painter},
    glow::{self, HasContext},
};
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};

struct GlassResources {
    program: glow::NativeProgram,
    texture: glow::NativeTexture,
    buffer: glow::NativeBuffer,
    vertex_array: Option<glow::NativeVertexArray>,
    texture_size: [i32; 2],
}

static GLASS_RESOURCES: OnceLock<Mutex<Option<Result<GlassResources, String>>>> = OnceLock::new();
static GLASS_RENDER_ERROR_REPORTED: AtomicBool = AtomicBool::new(false);

const VERTEX_POSITIONS: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];

const FRAGMENT_BODY: &str = r#"
uniform sampler2D u_backdrop;
uniform vec2 u_texel;
uniform vec2 u_uv_scale;
uniform vec2 u_size;
uniform float u_radius;
uniform vec2 u_pointer;
uniform float u_hover;
uniform float u_dark;

void main() {
    vec2 uv = v_uv;
    vec2 p = (uv - vec2(0.5)) * u_size;
    vec2 q = abs(p) - (u_size * 0.5 - vec2(u_radius));
    float distance_to_edge =
        length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - u_radius;
    if (distance_to_edge > 1.0) {
        discard;
    }
    float coverage = 1.0 - smoothstep(-1.0, 1.0, distance_to_edge);

    vec2 radial = normalize((uv - vec2(0.5)) + vec2(0.0001));
    float edge = smoothstep(0.12, 0.94, max(abs(uv.x * 2.0 - 1.0), abs(uv.y * 2.0 - 1.0)));
    vec2 texture_uv = uv * u_uv_scale;
    vec2 warped_uv = clamp(
        texture_uv + radial * u_texel * 2.4 * edge,
        vec2(0.0),
        u_uv_scale
    );
    vec2 blur_step = u_texel * 1.35;
    vec3 backdrop =
        TEXTURE_FN(u_backdrop, warped_uv).rgb * 0.40 +
        TEXTURE_FN(u_backdrop, warped_uv + vec2(blur_step.x, 0.0)).rgb * 0.15 +
        TEXTURE_FN(u_backdrop, warped_uv - vec2(blur_step.x, 0.0)).rgb * 0.15 +
        TEXTURE_FN(u_backdrop, warped_uv + vec2(0.0, blur_step.y)).rgb * 0.15 +
        TEXTURE_FN(u_backdrop, warped_uv - vec2(0.0, blur_step.y)).rgb * 0.15;

    vec3 tint = mix(vec3(0.94, 0.97, 1.0), vec3(0.12, 0.17, 0.24), u_dark);
    vec3 color = mix(backdrop, tint, mix(0.20, 0.30, u_dark));
    float cursor_light = exp(-distance(uv, u_pointer) * 18.0) * u_hover * 0.075;
    float edge_light = (1.0 - smoothstep(0.0, 7.0, -distance_to_edge)) * 0.035;
    color += vec3(cursor_light + edge_light);
    FRAGMENT_COLOR = vec4(color, coverage);
}
"#;

pub(crate) fn glass_backdrop_shape(
    rect: Rect,
    radius: u8,
    dark: bool,
    pointer: Option<Pos2>,
) -> Shape {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return Shape::Noop;
    }

    let pointer_uv = pointer
        .filter(|position| rect.contains(*position))
        .map(|position| {
            egui::vec2(
                (position.x - rect.left()) / rect.width(),
                1.0 - (position.y - rect.top()) / rect.height(),
            )
        })
        .unwrap_or(egui::Vec2::splat(-1.0));
    let hover = if pointer_uv.x >= 0.0 { 1.0 } else { 0.0 };
    let radius = f32::from(radius);

    let callback = CallbackFn::new(move |info, painter| {
        if let Err(error) = draw_glass_backdrop(info, painter, radius, pointer_uv, hover, dark) {
            if !GLASS_RENDER_ERROR_REPORTED.swap(true, Ordering::Relaxed) {
                eprintln!("Sticky: couldn't render Luma Glass backdrop: {error}");
            }
        }
    });
    Shape::Callback(PaintCallback {
        rect,
        callback: Arc::new(callback),
    })
}

pub(crate) fn paint_glass_overlay(painter: &egui::Painter, rect: Rect, radius: u8, dark: bool) {
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(radius),
        egui::Stroke::new(
            1.0,
            if dark {
                Color32::from_white_alpha(72)
            } else {
                Color32::from_rgb(180, 197, 216)
            },
        ),
        egui::StrokeKind::Inside,
    );
    if rect.width() > f32::from(radius) * 2.0 {
        painter.line_segment(
            [
                rect.left_top() + egui::vec2(f32::from(radius), 1.0),
                rect.right_top() - egui::vec2(f32::from(radius), 1.0),
            ],
            egui::Stroke::new(0.65, Color32::from_white_alpha(if dark { 60 } else { 104 })),
        );
    }
}

fn draw_glass_backdrop(
    info: PaintCallbackInfo,
    painter: &Painter,
    radius: f32,
    pointer_uv: egui::Vec2,
    hover: f32,
    dark: bool,
) -> Result<(), String> {
    let gl = painter.gl();
    let viewport = info.viewport_in_pixels();
    if viewport.width_px <= 0 || viewport.height_px <= 0 {
        return Ok(());
    }

    let resources_lock = GLASS_RESOURCES.get_or_init(|| Mutex::new(None));
    let mut resources_state = resources_lock
        .lock()
        .map_err(|_| "OpenGL resource cache is poisoned".to_owned())?;
    if resources_state.is_none() {
        *resources_state = Some(unsafe { create_resources(gl) });
    }
    let resources_result = resources_state
        .as_mut()
        .ok_or_else(|| "OpenGL resource cache is unavailable".to_owned())?;
    let resources = match resources_result {
        Ok(resources) => resources,
        Err(error) => return Err(error.clone()),
    };

    unsafe {
        if viewport.width_px > resources.texture_size[0]
            || viewport.height_px > resources.texture_size[1]
        {
            resources.texture_size = [
                resources.texture_size[0].max(viewport.width_px),
                resources.texture_size[1].max(viewport.height_px),
            ];
            gl.bind_texture(glow::TEXTURE_2D, Some(resources.texture));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                resources.texture_size[0],
                resources.texture_size[1],
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(None),
            );
        }

        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(resources.texture));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_S,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_WRAP_T,
            glow::CLAMP_TO_EDGE as i32,
        );
        gl.copy_tex_sub_image_2d(
            glow::TEXTURE_2D,
            0,
            0,
            0,
            viewport.left_px,
            viewport.from_bottom_px,
            viewport.width_px,
            viewport.height_px,
        );

        gl.use_program(Some(resources.program));
        if let Some(vertex_array) = resources.vertex_array {
            gl.bind_vertex_array(Some(vertex_array));
        }
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(resources.buffer));
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);

        let uniform = |name| gl.get_uniform_location(resources.program, name);
        gl.uniform_1_i32(uniform("u_backdrop").as_ref(), 0);
        gl.uniform_2_f32(
            uniform("u_texel").as_ref(),
            1.0 / resources.texture_size[0] as f32,
            1.0 / resources.texture_size[1] as f32,
        );
        gl.uniform_2_f32(
            uniform("u_uv_scale").as_ref(),
            viewport.width_px as f32 / resources.texture_size[0] as f32,
            viewport.height_px as f32 / resources.texture_size[1] as f32,
        );
        gl.uniform_2_f32(
            uniform("u_size").as_ref(),
            viewport.width_px as f32,
            viewport.height_px as f32,
        );
        gl.uniform_1_f32(uniform("u_radius").as_ref(), radius * info.pixels_per_point);
        gl.uniform_2_f32(uniform("u_pointer").as_ref(), pointer_uv.x, pointer_uv.y);
        gl.uniform_1_f32(uniform("u_hover").as_ref(), hover);
        gl.uniform_1_f32(uniform("u_dark").as_ref(), if dark { 1.0 } else { 0.0 });
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
    }
    Ok(())
}

unsafe fn create_resources(gl: &glow::Context) -> Result<GlassResources, String> {
    let shading_language = unsafe { gl.get_parameter_string(glow::SHADING_LANGUAGE_VERSION) };
    let is_es = shading_language.contains("OpenGL ES");
    let version = shading_language
        .split(|character: char| !character.is_ascii_digit() && character != '.')
        .find(|part| part.contains('.'))
        .unwrap_or("1.40");
    let mut components = version.split('.');
    let major = components
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(1);
    let minor = components
        .next()
        .and_then(|part| part.parse::<u32>().ok())
        .unwrap_or(40);
    let modern = major > 1 || (major == 1 && minor >= 40);
    let version_declaration = if is_es && modern {
        "#version 300 es\n"
    } else if is_es {
        "#version 100\n"
    } else if modern {
        "#version 140\n"
    } else {
        "#version 120\n"
    };
    let (vertex_interface, fragment_interface, fragment_output) = if modern && is_es {
        (
            "in vec2 a_pos;\nout vec2 v_uv;\n",
            "precision mediump float;\nin vec2 v_uv;\nout vec4 frag_color;\n",
            "frag_color",
        )
    } else if modern {
        (
            "in vec2 a_pos;\nout vec2 v_uv;\n",
            "in vec2 v_uv;\nout vec4 frag_color;\n",
            "frag_color",
        )
    } else {
        (
            "attribute vec2 a_pos;\nvarying vec2 v_uv;\n",
            if is_es {
                "precision mediump float;\nvarying vec2 v_uv;\n"
            } else {
                "varying vec2 v_uv;\n"
            },
            "gl_FragColor",
        )
    };
    let vertex_source = format!(
        "{version_declaration}{vertex_interface}void main() {{ v_uv = a_pos * 0.5 + 0.5; gl_Position = vec4(a_pos, 0.0, 1.0); }}"
    );
    let fragment_body = FRAGMENT_BODY
        .replace("FRAGMENT_COLOR", fragment_output)
        .replace("TEXTURE_FN", if modern { "texture" } else { "texture2D" });
    let fragment_source = format!("{version_declaration}{fragment_interface}{fragment_body}");

    let vertex_shader = unsafe { compile_shader(gl, glow::VERTEX_SHADER, &vertex_source) }?;
    let fragment_shader =
        match unsafe { compile_shader(gl, glow::FRAGMENT_SHADER, &fragment_source) } {
            Ok(shader) => shader,
            Err(error) => {
                unsafe { gl.delete_shader(vertex_shader) };
                return Err(error);
            }
        };
    let program = unsafe { gl.create_program() }.map_err(|error| {
        unsafe {
            gl.delete_shader(vertex_shader);
            gl.delete_shader(fragment_shader);
        }
        format!("couldn't create shader program: {error}")
    })?;
    unsafe {
        gl.attach_shader(program, vertex_shader);
        gl.attach_shader(program, fragment_shader);
        gl.bind_attrib_location(program, 0, "a_pos");
        if modern {
            gl.bind_frag_data_location(program, 0, "frag_color");
        }
        gl.link_program(program);
        gl.delete_shader(vertex_shader);
        gl.delete_shader(fragment_shader);
    }
    if !unsafe { gl.get_program_link_status(program) } {
        let log = unsafe { gl.get_program_info_log(program) };
        unsafe { gl.delete_program(program) };
        return Err(format!("couldn't link shader program: {log}"));
    }

    let buffer = unsafe { gl.create_buffer() }
        .map_err(|error| format!("couldn't create shader buffer: {error}"))?;
    let texture = unsafe { gl.create_texture() }
        .map_err(|error| format!("couldn't create backdrop texture: {error}"))?;
    let version_string = unsafe { gl.get_parameter_string(glow::VERSION) };
    let needs_vao_extension =
        version_string.starts_with("2.") || version_string.contains("OpenGL ES 2.");
    let supports_vertex_array = !needs_vao_extension
        || gl.supported_extensions().iter().any(|extension| {
            extension == "GL_ARB_vertex_array_object"
                || extension == "GL_OES_vertex_array_object"
                || extension == "OES_vertex_array_object"
        });
    let vertex_array = if supports_vertex_array {
        unsafe { gl.create_vertex_array() }.ok()
    } else {
        None
    };
    let vertex_bytes = VERTEX_POSITIONS
        .iter()
        .flat_map(|position| position.to_ne_bytes())
        .collect::<Vec<_>>();
    unsafe {
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &vertex_bytes, glow::STATIC_DRAW);
        if let Some(vertex_array) = vertex_array {
            gl.bind_vertex_array(Some(vertex_array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            gl.bind_vertex_array(None);
        }
        gl.bind_buffer(glow::ARRAY_BUFFER, None);
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MIN_FILTER,
            glow::LINEAR as i32,
        );
        gl.tex_parameter_i32(
            glow::TEXTURE_2D,
            glow::TEXTURE_MAG_FILTER,
            glow::LINEAR as i32,
        );
        gl.bind_texture(glow::TEXTURE_2D, None);
    }

    Ok(GlassResources {
        program,
        texture,
        buffer,
        vertex_array,
        texture_size: [0, 0],
    })
}

unsafe fn compile_shader(
    gl: &glow::Context,
    shader_type: u32,
    source: &str,
) -> Result<glow::NativeShader, String> {
    let shader = unsafe { gl.create_shader(shader_type) }
        .map_err(|error| format!("couldn't create shader: {error}"))?;
    unsafe {
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
    }
    if !unsafe { gl.get_shader_compile_status(shader) } {
        let log = unsafe { gl.get_shader_info_log(shader) };
        unsafe { gl.delete_shader(shader) };
        return Err(format!("couldn't compile shader: {log}"));
    }
    Ok(shader)
}
