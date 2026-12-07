#version 450

layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec2 in_uv;

layout(location = 0) out vec2 out_uv;

layout(set = 0, binding = 0) uniform Mvp {
    mat4 mvp;
} mvp;

void main() {
    gl_Position = mvp.mvp * vec4(in_pos, 1.0);
    out_uv = in_uv;
}
