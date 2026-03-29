use crate::geometry::Mesh;

use super::{Camera, Vec2, Vec3, Vec4, Vertex};

use glam::{Mat4, mat4};

pub fn transform(camera: &Camera, mesh: &Mesh) -> Vec<Vec4> {
    /* MVP Transformation */

    /* Model */
    // M = T * R * S
    let scale = Mat4::from_cols(
        Vec4::new(mesh.scale.x, 0.0, 0.0, 0.0),
        Vec4::new(0.0, mesh.scale.y, 0.0, 0.0),
        Vec4::new(0.0, 0.0, mesh.scale.z, 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ).transpose();

    let rotate_x = Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, mesh.rotation.x.cos(), -mesh.rotation.x.sin(), 0.0),
        Vec4::new(0.0, mesh.rotation.x.sin(), mesh.rotation.x.cos(), 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ).transpose();

    let rotate_y = Mat4::from_cols(
        Vec4::new(mesh.rotation.y.cos(), 0.0, mesh.rotation.y.sin(), 0.0),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        Vec4::new(-mesh.rotation.y.sin(), 0.0, mesh.rotation.y.cos(), 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ).transpose();

    let rotate_z = Mat4::from_cols(
        Vec4::new(mesh.rotation.z.cos(), -mesh.rotation.z.sin(), 0.0, 0.0),
        Vec4::new(mesh.rotation.z.sin(), mesh.rotation.z.cos(), 0.0, 0.0),
        Vec4::new(0.0, 0.0, 1.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ).transpose();

    let rotate = rotate_z * rotate_y * rotate_x;

    let translate = Mat4::from_cols(
        Vec4::new(1.0, 0.0, 0.0, mesh.transform.x),
        Vec4::new(0.0, 1.0, 0.0, mesh.transform.y),
        Vec4::new(0.0, 0.0, 1.0, mesh.transform.z),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ).transpose();

    let model = translate * rotate * scale;

    /* View */
    // Adjust all positions to be relative to camera facing -Z

    let f: Vec3 = (camera.transform - camera.look_at).normalize(); // Forward: Direction Vec3 for camera to look
    let r: Vec3 = (Vec3::new(0.0, 1.0, 0.0).cross(f)).normalize(); // Right
    let u: Vec3 = f.cross(r); // Up

    let view = Mat4::from_cols(
        Vec4::new(r.x, r.y, r.z, -r.dot(camera.transform)),
        Vec4::new(u.x, u.y, u.z, -u.dot(camera.transform)),
        Vec4::new(f.x, f.y, f.z, -f.dot(camera.transform)),
        Vec4::new(0.0, 0.0, 0.0, 1.0),
    ).transpose();

    /* Projection */
    // Converts from camera space to clip space
    // Perspective
    let aspect = camera.resolution.x / camera.resolution.y;
    let t = (camera.fov.to_radians() / 2.0).tan();

    let perspective = Mat4::from_cols(
        Vec4::new(1.0 / (aspect * t), 0.0, 0.0, 0.0),
        Vec4::new(0.0, 1.0 / t, 0.0, 0.0),
        Vec4::new(
            0.0,
            0.0,
            -(camera.far + camera.near) / (camera.far - camera.near),
            -2.0 * camera.far * camera.near / (camera.far - camera.near),
        ),
        Vec4::new(0.0, 0.0, -1.0, 0.0),
    ).transpose();

    let mvp = perspective * view * model;

    // apply to each point
    let mut transformed_vertexes: Vec<Vec4> = Vec::new();

    for v in mesh.vertices.iter() {
        let new_v = (mvp * Vec4::new(v.pos.x, v.pos.y, v.pos.z, 1.0));
        transformed_vertexes.push(new_v);
    }

    return transformed_vertexes;
}

pub fn projection(verticies: Vec<Vec4>, camera: &Camera) -> Vec<Vec2> {
    let mut projected_verticies: Vec<Vec2> = Vec::new();
    for v in verticies.iter() {
        projected_verticies.push(Vec2::new((v.x/v.w +1.0) /2.0 * camera.resolution.x, (1.0-v.y/v.w) /2.0 * camera.resolution.y));
    }
    return projected_verticies;
}