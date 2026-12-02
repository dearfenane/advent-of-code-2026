@group(0) @binding(0) var<storage, read> input: array<u32>;
@group(0) @binding(1) var<storage, read_write> total_distance: array<atomic<u32>>;
@group(0) @binding(2) var<storage, read_write> counts: array<atomic<u32>>;

fn character_to_number(c: u32) -> u32 {
    switch c {
        case 114u: { return 0u; }
        case 111u: { return 1u; }
        case 121u: { return 2u; }
        case 103u: { return 3u; }
        case 98u:  { return 4u; }
        case 118u: { return 5u; }
        default:   { return 0u; }
    }
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x + 1u >= arrayLength(&input)) {
        return;
    }

    let val1 = character_to_number(input[id.x]);
    let val2 = character_to_number(input[id.x + 1u]);

    if (val1 == val2) {
        atomicAdd(&total_distance[0], 6u);
    } else if (val1 > val2) {
        atomicAdd(&total_distance[0], 6u - val1 + val2);
    } else {
        atomicAdd(&total_distance[0], val2 - val1);
    }
}

@compute @workgroup_size(64)
fn count(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= arrayLength(&input)) {
       return;
    }

    atomicAdd(&counts[character_to_number(input[id.x])], 1u);
}

@compute @workgroup_size(1)
fn solve_part2() {
    let r = atomicLoad(&counts[0u]) - 1u;
    let o = atomicLoad(&counts[1u]);
    let y = atomicLoad(&counts[2u]);
    let g = atomicLoad(&counts[3u]);
    let b = atomicLoad(&counts[4u]);
    let v = atomicLoad(&counts[5u]);

    var curr: u32 = 0u;
    var total: u32 = r * 6u;

    if (v > 0u) {
        let jump = (5u + 6u - curr) % 6u;
        total += jump + (v - 1u) * 6u;
        curr = 5u;
    }

    if (b > 0u) {
        let jump = (4u + 6u - curr) % 6u;
        total += jump + (b - 1u) * 6u;
        curr = 4u;
    }

    if (g > 0u) {
        let jump = (3u + 6u - curr) % 6u;
        total += jump + (g - 1u) * 6u;
        curr = 3u;
    }

    if (y > 0u) {
        let jump = (2u + 6u - curr) % 6u;
        total += jump + (y - 1u) * 6u;
        curr = 2u;
    }

    if (o > 0u) {
        let jump = (1u + 6u - curr) % 6u;
        total += jump + (o - 1u) * 6u;
        curr = 1u;
    }

    atomicStore(&total_distance[0], total);
}
