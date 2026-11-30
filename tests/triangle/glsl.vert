#version 450

const vec2 POSITIONS[3] = {
    vec2(-0.5f, 0.5f),
    vec2(0.0f, -0.5f),
    vec2(0.5f, 0.5f)
};
const vec4 COLORS[3] = {
    vec4(1.0, 0.0, 0.0, 1.0),
    vec4(0.0, 1.0, 0.0, 1.0),
    vec4(0.0, 0.0, 1.0, 1.0)
};

layout(location = 0) out vec4 out_color;

void main() {
    uint idx = gl_VertexIndex;
    out_color = COLORS[idx];
    gl_Position = vec4(POSITIONS[idx], 0.0, 1.0f);
}
