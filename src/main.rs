use glam::{Vec2, Vec3, Vec4};
use minifb::{Key, Window, WindowOptions};

mod geometry;
mod math;
mod graphics;

use geometry::{Face, Mesh, Vertex};

use crate::math::{projection, transform};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;
const FOV: f32 = 90.0;

struct Camera {
    resolution: Vec2,
    transform: Vec3,
    look_at: Vec3,
    fov: f32,
    near: f32,
    far: f32,
}

fn main() {
    //let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
    let mut buffer = graphics::Buffer::new(WIDTH, HEIGHT);
    buffer.clear();
    let mut window = Window::new(
        "3D Rendering Perspective",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap();
    window.set_target_fps(60);

    let camera = Camera {
        resolution: Vec2::new(WIDTH as f32, HEIGHT as f32),
        transform: Vec3::new(0.0, 0.0, 2.0),
        look_at: Vec3::new(0.0, 0.0, -1.0),
        fov: FOV,
        near: 1.0,
        far: 1000.0,
    };
    let mut cube_mesh = Mesh::cube();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        //buffer.fill(0);

        // Transform -> Project
        let viewport_points = projection(transform(&camera, &cube_mesh), &camera);

        cube_mesh.rotation.x += 0.01;
        cube_mesh.rotation.y += 0.01;
        cube_mesh.rotation.z += 0.01;

        buffer.clear();
        buffer.debug_draw_points(&viewport_points);

        window.update_with_buffer(&buffer.buffer, WIDTH, HEIGHT).unwrap();
    }
}
