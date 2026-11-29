#version 450

layout(set = 0, binding = 0) uniform Buffer {
    mat4 mv;
} buf;

layout(push_constant) uniform Pc {
    mat4 p;
} pc;

layout(constant_id = 0) const uint INPUT_LEN = 2;

layout(location = 0) in vec3 in_pos[INPUT_LEN];
layout(location = 2) in vec2 in_uv;

void main() {
    gl_Position = buf.mv * pc.p * vec4(in_pos[0], 1.0);
}
