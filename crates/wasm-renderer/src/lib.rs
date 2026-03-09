//! # wasm-renderer
//!
//! A foundational WebAssembly rendering engine exposing:
//! - **Canvas2D** — 2-D drawing via the browser Canvas API
//! - **WebGL** — hardware-accelerated 3-D pipeline (triangle proof-of-concept)
//! - **Scene graph** — minimal `Node` tree managed entirely in Rust
//!
//! Build:  `wasm-pack build crates/wasm-renderer --target web`

use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, WebGlRenderingContext as GL};

// ─── Panic hook — pretty errors in browser console ───────────
#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
    wasm_logger::init(wasm_logger::Config::default());
    log::info!("wasm-renderer initialised");
}

// ═══════════════════════════════════════════════════════════════
//  1. Canvas 2D
// ═══════════════════════════════════════════════════════════════

/// Wraps a `<canvas>` element and provides 2-D drawing helpers.
#[wasm_bindgen]
pub struct Canvas2D {
    ctx: CanvasRenderingContext2d,
    width: f64,
    height: f64,
}

#[wasm_bindgen]
impl Canvas2D {
    /// Create from the HTML canvas element id.
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<Canvas2D, JsValue> {
        let window   = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        let canvas   = document
            .get_element_by_id(canvas_id)
            .ok_or("canvas not found")?
            .dyn_into::<HtmlCanvasElement>()?;

        let ctx = canvas
            .get_context("2d")?
            .ok_or("could not get 2d context")?
            .dyn_into::<CanvasRenderingContext2d>()?;

        Ok(Canvas2D {
            width:  canvas.width()  as f64,
            height: canvas.height() as f64,
            ctx,
        })
    }

    /// Clear the canvas.
    pub fn clear(&self, color: &str) {
        self.ctx.set_fill_style_str(color);
        self.ctx.fill_rect(0.0, 0.0, self.width, self.height);
    }

    /// Draw a filled rectangle.
    pub fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64, color: &str) {
        self.ctx.set_fill_style_str(color);
        self.ctx.fill_rect(x, y, w, h);
    }

    /// Draw a filled circle.
    pub fn fill_circle(&self, cx: f64, cy: f64, r: f64, color: &str) {
        self.ctx.begin_path();
        self.ctx
            .arc(cx, cy, r, 0.0, std::f64::consts::TAU)
            .unwrap();
        self.ctx.set_fill_style_str(color);
        self.ctx.fill();
    }

    /// Draw a line.
    pub fn stroke_line(&self, x0: f64, y0: f64, x1: f64, y1: f64, color: &str, width: f64) {
        self.ctx.begin_path();
        self.ctx.move_to(x0, y0);
        self.ctx.line_to(x1, y1);
        self.ctx.set_stroke_style_str(color);
        self.ctx.set_line_width(width);
        self.ctx.stroke();
    }

    /// Draw text.
    pub fn draw_text(&self, text: &str, x: f64, y: f64, font: &str, color: &str) {
        self.ctx.set_font(font);
        self.ctx.set_fill_style_str(color);
        self.ctx.fill_text(text, x, y).unwrap();
    }

    /// Render a demo scene (grid + circles + labels).
    pub fn demo_scene(&self) {
        self.clear("#1a1a2e");

        // Grid
        let step = 40.0;
        let mut x = 0.0;
        while x <= self.width {
            self.stroke_line(x, 0.0, x, self.height, "#2a2a4e", 0.5);
            x += step;
        }
        let mut y = 0.0;
        while y <= self.height {
            self.stroke_line(0.0, y, self.width, y, "#2a2a4e", 0.5);
            y += step;
        }

        // Coloured circles
        let circles: &[(f64, f64, f64, &str)] = &[
            (120.0, 120.0, 50.0, "#e94560"),
            (280.0, 180.0, 35.0, "#0f3460"),
            (400.0, 100.0, 60.0, "#533483"),
        ];
        for &(cx, cy, r, col) in circles {
            self.fill_circle(cx, cy, r, col);
        }

        self.draw_text("wasm-renderer", 20.0, 30.0, "bold 18px monospace", "#e0e0e0");
    }
}

// ═══════════════════════════════════════════════════════════════
//  2. WebGL — coloured triangle
// ═══════════════════════════════════════════════════════════════

const VERT_SRC: &str = r#"
    attribute vec2 aPos;
    attribute vec3 aColor;
    varying   vec3 vColor;
    void main() {
        vColor      = aColor;
        gl_Position = vec4(aPos, 0.0, 1.0);
    }
"#;

const FRAG_SRC: &str = r#"
    precision mediump float;
    varying vec3 vColor;
    void main() {
        gl_FragColor = vec4(vColor, 1.0);
    }
"#;

/// Minimal WebGL renderer.  Call `render()` each frame.
#[wasm_bindgen]
pub struct WebGlRenderer {
    gl:      GL,
    program: web_sys::WebGlProgram,
}

#[wasm_bindgen]
impl WebGlRenderer {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<WebGlRenderer, JsValue> {
        let window   = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        let canvas   = document
            .get_element_by_id(canvas_id)
            .ok_or("canvas not found")?
            .dyn_into::<HtmlCanvasElement>()?;

        let gl = canvas
            .get_context("webgl")?
            .ok_or("no webgl")?
            .dyn_into::<GL>()?;

        let program = link_program(&gl, VERT_SRC, FRAG_SRC)?;
        gl.use_program(Some(&program));

        // Interleaved vertex buffer: [x, y,  r, g, b] × 3 vertices
        #[rustfmt::skip]
        let vertices: [f32; 15] = [
         //  x      y     R     G     B
            0.0,   0.6,  1.0,  0.2,  0.2,   // top    — red
           -0.5,  -0.4,  0.2,  1.0,  0.2,   // bottom-left  — green
            0.5,  -0.4,  0.2,  0.2,  1.0,   // bottom-right — blue
        ];

        let buf = gl.create_buffer().ok_or("buffer failed")?;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&buf));
        unsafe {
            let view = js_sys::Float32Array::view(&vertices);
            gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::STATIC_DRAW);
        }

        let stride = (5 * std::mem::size_of::<f32>()) as i32;
        let a_pos = gl.get_attrib_location(&program, "aPos") as u32;
        gl.vertex_attrib_pointer_with_i32(a_pos, 2, GL::FLOAT, false, stride, 0);
        gl.enable_vertex_attrib_array(a_pos);

        let a_col = gl.get_attrib_location(&program, "aColor") as u32;
        gl.vertex_attrib_pointer_with_i32(a_col, 3, GL::FLOAT, false, stride, 8);
        gl.enable_vertex_attrib_array(a_col);

        Ok(WebGlRenderer { gl, program })
    }

    /// Clear and draw the triangle.
    pub fn render(&self) {
        self.gl.clear_color(0.1, 0.1, 0.1, 1.0);
        self.gl.clear(GL::COLOR_BUFFER_BIT);
        self.gl.use_program(Some(&self.program));
        self.gl.draw_arrays(GL::TRIANGLES, 0, 3);
    }
}

fn compile_shader(gl: &GL, kind: u32, src: &str) -> Result<web_sys::WebGlShader, JsValue> {
    let shader = gl.create_shader(kind).ok_or("shader failed")?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, GL::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        Err(gl.get_shader_info_log(&shader).unwrap_or_default().into())
    }
}

fn link_program(gl: &GL, vert: &str, frag: &str) -> Result<web_sys::WebGlProgram, JsValue> {
    let vs = compile_shader(gl, GL::VERTEX_SHADER, vert)?;
    let fs = compile_shader(gl, GL::FRAGMENT_SHADER, frag)?;
    let prog = gl.create_program().ok_or("program failed")?;
    gl.attach_shader(&prog, &vs);
    gl.attach_shader(&prog, &fs);
    gl.link_program(&prog);
    if gl.get_program_parameter(&prog, GL::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(prog)
    } else {
        Err(gl.get_program_info_log(&prog).unwrap_or_default().into())
    }
}

// ═══════════════════════════════════════════════════════════════
//  3. Scene graph (pure Rust, no JS dependencies)
// ═══════════════════════════════════════════════════════════════

/// A node in a 2-D scene graph.
#[derive(Debug, Clone)]
pub struct SceneNode {
    pub id:       String,
    pub x:        f32,
    pub y:        f32,
    pub rotation: f32,         // radians
    pub scale:    f32,
    pub children: Vec<SceneNode>,
}

impl SceneNode {
    pub fn new(id: impl Into<String>, x: f32, y: f32) -> Self {
        SceneNode { id: id.into(), x, y, rotation: 0.0, scale: 1.0, children: vec![] }
    }

    pub fn add_child(&mut self, child: SceneNode) {
        self.children.push(child);
    }

    /// Walk the tree depth-first.
    pub fn walk(&self, depth: usize) {
        let indent = "  ".repeat(depth);
        log::debug!("{indent}{} @ ({:.1},{:.1})", self.id, self.x, self.y);
        for child in &self.children {
            child.walk(depth + 1);
        }
    }
}

/// Build and return a demo scene tree (callable from JS).
#[wasm_bindgen]
pub fn demo_scene_json() -> String {
    let mut root = SceneNode::new("root", 0.0, 0.0);
    let mut body = SceneNode::new("body", 100.0, 200.0);
    body.add_child(SceneNode::new("head", 0.0, -60.0));
    body.add_child(SceneNode::new("left-arm", -40.0, 0.0));
    body.add_child(SceneNode::new("right-arm", 40.0, 0.0));
    root.add_child(body);
    root.add_child(SceneNode::new("ground", 0.0, 400.0));

    // Simple JSON serialization without extra deps
    fn node_to_json(n: &SceneNode) -> String {
        let children: Vec<String> = n.children.iter().map(node_to_json).collect();
        format!(
            r#"{{"id":"{}","x":{:.1},"y":{:.1},"children":[{}]}}"#,
            n.id, n.x, n.y,
            children.join(",")
        )
    }
    node_to_json(&root)
}
