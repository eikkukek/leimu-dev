use leimu::bytemuck::{AnyBitPattern, NoUninit};

use arrayvec::ArrayVec;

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

#[repr(C, packed)]
#[derive(Clone, Copy, AnyBitPattern, NoUninit)]
pub struct Face {
    pub indices: [u32; 3],
    pub adj: [u32; 3],
}

pub struct Mesh {
    pub vertex_buffer: leimu::Buffer,
    pub index_buffer: leimu::Buffer,
    pub face_buffers: [leimu::Buffer; 3],
}

impl Mesh {

    pub fn _new(
        device: &leimu::Device,
        vertices: &[Vertex],
        indices: &[u32],
    ) -> Result<Self, leimu::AnyError> {
        assert!(indices.len().is_multiple_of(3));
        #[derive(Clone)]
        struct FaceTmp {
            pub indices: [u32; 3],
            pub adj: ArrayVec<u32, 3>,
        }
        let num_faces = indices.len() / 3;
        let mut faces_tmp = Vec::with_capacity(
            num_faces,
        );
        faces_tmp.resize(
            num_faces,
            FaceTmp {
                indices: [0; 3],
                adj: ArrayVec::new(),
            }
        );
        let mut faces = Vec::with_capacity(
            num_faces,
        );
        for (i, &[a, b, c]) in indices.as_chunks::<3>().0
            .iter()
            .enumerate()
            .take(num_faces - 1)
        {
            let mut f = faces_tmp[i].clone();
            let [av, bv, cv] = [
                vertices[a as usize].pos,
                vertices[b as usize].pos,
                vertices[c as usize].pos,
            ];
            for (j, other) in indices.as_chunks::<3>().0.iter()
                .map(|&[a, b, c]|[
                    vertices[a as usize].pos,
                    vertices[b as usize].pos,
                    vertices[c as usize].pos,
                ])
                .enumerate()
                .skip(i + 1)
            {
                let a_shared = other
                    .into_iter()
                    .find(|&x| av == x);
                let b_shared = other
                    .into_iter()
                    .find(|&x| bv == x);
                let c_shared = other
                    .into_iter()
                    .find(|&x| cv == x);
                let adjs =
                    a_shared.is_some() as u32
                    + b_shared.is_some() as u32
                    + c_shared.is_some() as u32;
                assert!(adjs != 3);
                if adjs == 2
                {
                    f.adj.push(j as u32);
                    let j_f = &mut faces_tmp[j];
                    j_f.adj.push(i as u32);
                }
            }
            faces.push(Face {
                indices: f.indices,
                adj: f.adj.clone().into_inner().unwrap(),
            });
        }
        let face_buffers = super::array_from_fn_result::<
            _, _, leimu::AnyError
        >(|_| {
            let buf = device.create_buffer(
                leimu::BufferAttributes {
                    tag: None,
                    size: (size_of::<u32>()
                        + size_of_val(faces.as_slice())
                    ) as leimu::DeviceSize,
                    usage: leimu::BufferUsages::STORAGE_BUFFER,
                    memory_type:
                        leimu::MemoryType::HostVisiblePreferDeviceLocal,
                },
                None,
            )?;
            buf.map(
                leimu::MapMode::WriteOnly,
                super::duration_secs_f32(0.0),
                |mut map| {
                    let mut map = map.write_only_slice(4..)?
                        .try_cast_slice::<Face>()?;
                    map.copy_from_slice(&faces);
                    Ok(())
                },
            )?;
            Ok(buf)
        })?;
        Ok(Self {
            vertex_buffer: todo!(),
            index_buffer: todo!(),
            face_buffers
        })
    }
}
