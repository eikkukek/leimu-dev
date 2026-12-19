use leimu::bytemuck::{AnyBitPattern, NoUninit};

#[repr(C, packed)]
#[derive(Clone, Copy, AnyBitPattern, NoUninit, PartialEq, Debug)]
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

pub struct Mesh {
    pub vertex_buffer: leimu::Buffer,
    pub index_buffer: leimu::Buffer,
}

impl Mesh {

    pub fn new(
        device: &leimu::Device,
        vertices: &[Vertex],
        indices: &[u32],
    ) -> Result<Self, leimu::AnyError> {
        let vertex_buffer = device.create_buffer(
            leimu::BufferAttributes {
                tag: None,
                size: size_of_val(vertices) as leimu::DeviceSize,
                usage: leimu::BufferUsages::STORAGE_BUFFER
                    | leimu::BufferUsages::VERTEX_BUFFER,
                memory_type: leimu::MemoryType::HostVisiblePreferDeviceLocal,
                ..Default::default()
            },
            None
        )?;
        let index_buffer = device.create_buffer(
            leimu::BufferAttributes {
                tag: None,
                size: size_of_val(indices) as leimu::DeviceSize,
                usage: leimu::BufferUsages::INDEX_BUFFER,
                memory_type: leimu::MemoryType::HostVisiblePreferDeviceLocal,
                ..Default::default()
            },
            None,
        )?;
        vertex_buffer.map(
            leimu::MapMode::WriteOnly,
            super::duration_secs_f32(0.0),
            |mut map| {
                let mut map = map
                    .write_only_slice(..)?
                    .try_cast_slice()?;
                map.copy_from_slice(vertices);
                Ok(())
            }
        )?;
        index_buffer.map(
            leimu::MapMode::WriteOnly,
            super::duration_secs_f32(0.0),
            |mut map| {
                let mut map = map
                    .write_only_slice(..)?
                    .try_cast_slice()?;
                map.copy_from_slice(indices);
                Ok(())
            }
        )?;
        Ok(Self {
            vertex_buffer,
            index_buffer,
        })
    }
}
