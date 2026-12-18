#version 450

const vec2 POSITIONS[6] = {
      vec2(-1.0,  1.0)
    , vec2(-1.0, -1.0)
    , vec2( 1.0,  1.0)
    , vec2( 1.0,  1.0)
    , vec2(-1.0, -1.0)
    , vec2( 1.0, -1.0)
};

const vec2 UVS[6] = {
      vec2(0.0, 0.0)
    , vec2(0.0, 1.0)
    , vec2(1.0, 0.0)
    , vec2(1.0, 0.0)
    , vec2(0.0, 1.0)
    , vec2(1.0, 1.0)
};

layout(location = 0) out vec2 out_uv;

void main() {
    vec2 pos = POSITIONS[gl_VertexIndex];
    gl_Position = vec4(pos.x, -pos.y, 0.0, 1.0);
    out_uv = UVS[gl_VertexIndex];
}
