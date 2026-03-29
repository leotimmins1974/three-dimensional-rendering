use glam::Vec2;

use crate::geometry::Vertex;

use super::geometry::Face;

pub struct Buffer {
    pub buffer: Vec<u32>,
    width: usize,
    height: usize,
}

impl Buffer {
    pub fn new(width:usize,height:usize) -> Buffer{
        Buffer{ buffer: vec![0;width*height], width, height}
    }

    pub fn clear(&mut self) {
        self.buffer.fill(Self::argb_to_u32(255,5,5,25));
    }

    fn argb_to_u32(a:u8,r:u8,g:u8,b:u8) -> u32 {
        u32::from_be_bytes([a,r,g,b])
    }

    pub fn debug_draw_points (&mut self, points: & Vec<Vec2>) {
        // Clip offscreen points

        for p in points.iter().filter(|v| (v.x.round() as usize) < self.width && (v.y.round() as usize) < self.height ) {
            self.buffer[p.y.round() as usize * self.width + p.x.round() as usize] = Self::argb_to_u32(255, 255, 255, 255);
        }
    }

    pub fn draw_mesh_face(faces:Vec<Face>, verticies:Vec<Vertex>) {
        
    }

}