struct VertexOut {
    @builtin(position) position: vec4f,
};

struct Cell {
    foreground: u32,
    background: u32,
    glyph: u32,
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

    // Terminal SGR colors are RGB-only, so keep alpha opaque for parity.
    let background = unpack4x8unorm(cells[index].background);
    return vec4f(background.rgb, 1.0);
}
