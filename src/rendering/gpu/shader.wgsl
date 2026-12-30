struct VertexOut {
    @builtin(position) position: vec4f,
};

struct Cell {
    word0: u32, // [fg.r, fg.g, fg.b, glyph]
    word1: u32, // [bg.r, bg.g, bg.b, pad]
};

struct Grid {
    size: vec2u,
    cell_size: vec2u,
};

@group(0) @binding(0) var<storage, read> cells: array<Cell>;
@group(0) @binding(1) var<uniform> grid: Grid;

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let corners = array<vec2f, 3>(
        vec2f(-1.0, -1.0),
        vec2f( 3.0, -1.0),
        vec2f(-1.0,  3.0),
    );

    let p = corners[index];

    var out: VertexOut;
    out.position = vec4f(p, 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let coord = vec2u(floor(position.xy / vec2f(grid.cell_size)));

    if (coord.x >= grid.size.x || coord.y >= grid.size.y) {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }

    let index = coord.y * grid.size.x + coord.x;
    let cell = cells[index];

    let foreground = unpack4x8unorm(cell.word0).rgb;
    let background = unpack4x8unorm(cell.word1).rgb;
    let glyph = cell.word0 >> 24u;

    return vec4f(background, 1.0);
}
