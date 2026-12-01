#version 450

const vec2 POSITIONS[3] = {
    vec2(-0.5f, 0.5f),
    vec2(0.0f, -0.5f),
    vec2(0.5f, 0.5f)
};

layout(set = 0, binding = 0) uniform Color {
    uvec3 data;
} colors;

layout(location = 0) out vec4 out_color;

vec4 unpack_color(uint color) {
    return vec4(
        (color & 0xFF) / 255.0f,
        ((color >> 8) & 0xFF) / 255.0f,
        ((color >> 16) & 0xFF) / 255.0f,
        1.0f
    );
}

void main() {
    uint idx = gl_VertexIndex;
    out_color = unpack_color(colors.data[idx]);
    gl_Position = vec4(POSITIONS[idx], 0.0, 1.0f);
}
