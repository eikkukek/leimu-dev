use leimu::bytemuck::{NoUninit, AnyBitPattern};

#[repr(C, packed)]
#[derive(Clone, Copy, NoUninit, AnyBitPattern, PartialEq, Debug)]
pub struct Vertex {
    pub pos: glam::Vec3,
    pub uv: glam::Vec2,
}

pub const fn vertex(
    pos: glam::Vec3,
    uv: glam::Vec2,
) -> Vertex {
    Vertex {
        pos,
        uv,
    }
}

static POSITIONS: [glam::Vec3; 8] = [
    glam::vec3(-0.5, -0.5, -0.5),
    glam::vec3(-0.5, 0.5, -0.5),
    glam::vec3(0.5, 0.5, -0.5),
    glam::vec3(0.5, -0.5, -0.5),
    glam::vec3(-0.5, -0.5, 0.5),
    glam::vec3(-0.5, 0.5, 0.5),
    glam::vec3(0.5, 0.5, 0.5),
    glam::vec3(0.5, -0.5, 0.5),
];

static UVS: [glam::Vec2; 4] = [
    glam::vec2(0.0, 0.0),
    glam::vec2(1.0, 0.0),
    glam::vec2(1.0, 1.0),
    glam::vec2(0.0, 1.0),
];

pub static VERTICES: [Vertex; 19] = [
    // Bottom left front
    vertex(POSITIONS[0], UVS[3]),
    // Top right front
    vertex(POSITIONS[2], UVS[1]),
    // Top left front
    vertex(POSITIONS[1], UVS[0]),
    // Bottom right front
    // Top right bottom
    vertex(POSITIONS[3], UVS[2]),

    // Bottom left right 
    vertex(POSITIONS[3], UVS[3]),
    // Top right right
    vertex(POSITIONS[6], UVS[1]),
    // Top left right
    vertex(POSITIONS[2], UVS[0]),
    // Bottom right right
    // Bottom right bottom
    vertex(POSITIONS[7], UVS[2]),

    // Bottom left back
    vertex(POSITIONS[7], UVS[3]),
    // Top right back
    vertex(POSITIONS[5], UVS[1]),
    // Top left back
    vertex(POSITIONS[6], UVS[0]),
    // Bottom right back 
    vertex(POSITIONS[4], UVS[2]),

    // Bottom left left
    // Bottom left bottom
    vertex(POSITIONS[4], UVS[3]),
    // Top right left
    vertex(POSITIONS[1], UVS[1]),
    // Top left left
    vertex(POSITIONS[5], UVS[0]),
    // Bottom right left
    vertex(POSITIONS[0], UVS[2]),

    // Bottom left top
    vertex(POSITIONS[1], UVS[3]),
    // Bottom right top
    vertex(POSITIONS[2], UVS[2]),

    // Top left bottom
    vertex(POSITIONS[0], UVS[0]),
];

pub fn assert_no_dup() {
    for (i, &a) in VERTICES[0..VERTICES.len() -1].iter().enumerate() {
        for &b in  VERTICES[i+1..].iter() {
            assert_ne!(a, b);
        }
    }
}

pub static INDICES: [u8; 36] = [
    0, 1, 2,
    1, 0, 3,

    4, 5, 6,
    5, 4, 7,

    8, 9, 10,
    9, 8, 11,

    12, 13, 14,
    13, 12, 15,

    16, 5, 14,
    5, 16, 17,

    12, 3, 18,
    3, 12, 7,
];
