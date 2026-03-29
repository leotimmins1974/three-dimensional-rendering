use glam::{Vec2, Vec3, Vec4};

pub struct Vertex {
    pub pos: Vec3,
}

impl Vertex {
    pub fn new(pos: Vec3) -> Vertex {
        Vertex { pos: pos }
    }
}

pub struct Face {
    pub indices: [usize; 3],
}

impl Face {
    pub fn new(indicies: [usize; 3]) -> Face {
        Face { indices: indicies }
    }
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<Face>,
    pub transform: Vec4,
    pub rotation: Vec4,
    pub scale: Vec4,
}

impl Mesh {
    pub fn new(
        verticies: Vec<Vertex>,
        faces: Vec<Face>,
        transform: Vec4,
        rotation: Vec4,
        scale: Vec4,
    ) -> Mesh {
        Mesh {
            vertices: verticies,
            faces: faces,
            transform,
            rotation,
            scale,
        }
    }

    pub fn cube() -> Self {
        let vertices = vec![
            Vertex {
                pos: Vec3::new(-0.5, -0.5, -0.5),
            },
            Vertex {
                pos: Vec3::new(0.5, -0.5, -0.5),
            },
            Vertex {
                pos: Vec3::new(-0.5, 0.5, -0.5),
            },
            Vertex {
                pos: Vec3::new(0.5, 0.5, -0.5),
            },
            Vertex {
                pos: Vec3::new(-0.5, -0.5, 0.5),
            },
            Vertex {
                pos: Vec3::new(0.5, -0.5, 0.5),
            },
            Vertex {
                pos: Vec3::new(-0.5, 0.5, 0.5),
            },
            Vertex {
                pos: Vec3::new(0.5, 0.5, 0.5),
            },
        ];

        let faces = vec![
            Face { indices: [4, 5, 7] },
            Face { indices: [4, 7, 6] },
            Face { indices: [1, 0, 2] },
            Face { indices: [1, 2, 3] },
            Face { indices: [0, 4, 6] },
            Face { indices: [0, 6, 2] },
            Face { indices: [5, 1, 3] },
            Face { indices: [5, 3, 7] },
            Face { indices: [6, 7, 3] },
            Face { indices: [6, 3, 2] },
            Face { indices: [0, 1, 5] },
            Face { indices: [0, 5, 4] },
        ];

        Self {
            vertices,
            faces,
            transform: Vec4::new(0.0, 0.0, 0.0, 1.0),
            rotation: Vec4::new(0.0, 0.0, 0.0, 1.0),
            scale: Vec4::new(1.0, 1.0, 1.0, 1.0),
        }
    }
}
