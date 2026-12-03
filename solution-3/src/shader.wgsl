@group(0) @binding(0) var<storage, read> input: array<u32>;
@group(0) @binding(1) var<storage, read_write> counts: array<atomic<u32>>;

fn coords_to_idx(x: u32, y: u32) -> u32 {
   return y * 141 + x;
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
   if (id.x >= arrayLength(&input) || input[id.x] == 0u) { return; }

   let x = id.x % 141u;
   let y = id.x / 141u;

   for (var i = x + 1u; i < 141u; i++) {
       let side = i - x;
       if (y + side >= 141u) { break; }

       for (var dy = 0u; dy <= x && y + side + dy < 141u; dy++) {
            if (input[coords_to_idx(i, y + dy)] == 1u &&
	        input[coords_to_idx(x - dy, y + side)] == 1u &&
	        input[coords_to_idx(i - dy, y + side + dy)] == 1u)
	    {
                atomicAdd(&counts[1], 1u);
	    }
       }

       if (input[coords_to_idx(i, y)] == 0u) {
           continue;
       }

       if (input[coords_to_idx(i, y + side)] == 1u && input[coords_to_idx(x, y + side)] == 1u) {
           atomicAdd(&counts[0], 1u);
       }
    }
}
