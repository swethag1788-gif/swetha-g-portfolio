mod config;

use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext, WebGlProgram, WebGlShader, WebGlUniformLocation};

const VERT_SRC: &str = include_str!("shaders/portal.vert");
const FRAG_SRC: &str = include_str!("shaders/portal.frag");

#[wasm_bindgen]
pub struct CosmicPortal {
    gl: WebGl2RenderingContext,
    program: WebGlProgram,
    u_time: Option<WebGlUniformLocation>,
    u_resolution: Option<WebGlUniformLocation>,
    u_warp: Option<WebGlUniformLocation>,
    u_dark_mode: Option<WebGlUniformLocation>,
}

#[wasm_bindgen]
impl CosmicPortal {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement) -> Result<CosmicPortal, JsValue> {
        console_error_panic_hook::set_once();

        let gl = canvas
            .get_context("webgl2")?
            .ok_or_else(|| JsValue::from_str("WebGL2 not supported"))?
            .dyn_into::<WebGl2RenderingContext>()?;

        let vert_shader = compile_shader(&gl, WebGl2RenderingContext::VERTEX_SHADER, VERT_SRC)?;
        let frag_shader = compile_shader(&gl, WebGl2RenderingContext::FRAGMENT_SHADER, FRAG_SRC)?;
        let program = link_program(&gl, &vert_shader, &frag_shader)?;

        gl.use_program(Some(&program));

        let vertices: [f32; 12] = [
            -1.0, -1.0,
             1.0, -1.0,
            -1.0,  1.0,
            -1.0,  1.0,
             1.0, -1.0,
             1.0,  1.0,
        ];

        let buffer = gl.create_buffer().ok_or("Failed to create buffer")?;
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&buffer));

        unsafe {
            let vert_array = js_sys::Float32Array::view(&vertices);
            gl.buffer_data_with_array_buffer_view(
                WebGl2RenderingContext::ARRAY_BUFFER,
                &vert_array,
                WebGl2RenderingContext::STATIC_DRAW,
            );
        }

        let pos_attr = gl.get_attrib_location(&program, "a_position") as u32;
        gl.vertex_attrib_pointer_with_i32(pos_attr, 2, WebGl2RenderingContext::FLOAT, false, 0, 0);
        gl.enable_vertex_attrib_array(pos_attr);

        let u_time = gl.get_uniform_location(&program, "u_time");
        let u_resolution = gl.get_uniform_location(&program, "u_resolution");
        let u_warp = gl.get_uniform_location(&program, "u_warp");
        let u_dark_mode = gl.get_uniform_location(&program, "u_dark_mode");

        Ok(CosmicPortal {
            gl,
            program,
            u_time,
            u_resolution,
            u_warp,
            u_dark_mode,
        })
    }

    pub fn render(&self, time_sec: f32, width: f32, height: f32, warp: f32, dark_mode: bool) {
        self.gl.viewport(0, 0, width as i32, height as i32);
        self.gl.use_program(Some(&self.program));
        self.gl.uniform1f(self.u_time.as_ref(), time_sec);
        self.gl.uniform2f(self.u_resolution.as_ref(), width, height);
        self.gl.uniform1f(self.u_warp.as_ref(), warp);
        self.gl.uniform1f(self.u_dark_mode.as_ref(), if dark_mode { 1.0 } else { 0.0 });
        self.gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 6);
    }
}

#[wasm_bindgen]
pub fn get_portfolio_config_json() -> String {
    serde_json::to_string(&config::CONFIG).unwrap_or_else(|_| "{}".to_string())
}

#[wasm_bindgen]
pub fn get_projects_json() -> String {
    serde_json::to_string(&config::PROJECTS_LIST).unwrap_or_else(|_| "[]".to_string())
}

fn compile_shader(
    gl: &WebGl2RenderingContext,
    shader_type: u32,
    source: &str,
) -> Result<WebGlShader, String> {
    let shader = gl
        .create_shader(shader_type)
        .ok_or_else(|| String::from("Unable to create shader object"))?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);

    if gl
        .get_shader_parameter(&shader, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        Err(gl
            .get_shader_info_log(&shader)
            .unwrap_or_else(|| String::from("Unknown shader compile error")))
    }
}

fn link_program(
    gl: &WebGl2RenderingContext,
    vert_shader: &WebGlShader,
    frag_shader: &WebGlShader,
) -> Result<WebGlProgram, String> {
    let program = gl
        .create_program()
        .ok_or_else(|| String::from("Unable to create shader program"))?;
    gl.attach_shader(&program, vert_shader);
    gl.attach_shader(&program, frag_shader);
    gl.link_program(&program);

    if gl
        .get_program_parameter(&program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(program)
    } else {
        Err(gl
            .get_program_info_log(&program)
            .unwrap_or_else(|| String::from("Unknown program link error")))
    }
}
