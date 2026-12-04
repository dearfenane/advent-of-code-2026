@group(0) @binding(0) var<storage, read> input: array<u32>;
@group(0) @binding(1) var<storage, read_write> counts: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read> input2: array<u32>;

@compute @workgroup_size(64)
fn part2(@builtin(global_invocation_id) id: vec3<u32>) {
   let n = arrayLength(&input2);
   let l = id.x + 1u;

   if (l > n) { return; }

   var valid = true;

   for (var r = 0u; r < l; r++) {
      var expected = 0u;

      for (var i = r; i < n; i += l) {
         if (input2[i] == 63u) { continue; }

         if (expected == 0u) {
            expected = input2[i];
         } else if (input2[i] != expected) {
            valid = false;
            break;
         }
      }

      if (!valid) { break; }
   }

   if (valid) {
      atomicMin(&counts[1], l);
   }
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
   let n = arrayLength(&input);
   if (id.x >= n || (id.x > 0u && input[id.x - 1u] != 10u)) { return; }

   var end = id.x;
   while (end < n && input[end] != 10u) { end += 1u; }
   if (end == id.x) { return; }

   for (var l = 1u; l <= end - id.x; l++) {
       var valid = true;
       for (var r = 0u; r < l && valid; r++) {
           var expected = 0u;
           for (var i = id.x + r; i < end; i += l) {
               let ch = input[i];
               if (ch == 63u) { continue; }
               if (expected == 0u) { expected = ch; }
               else if (ch != expected) { valid = false; break; }
           }
       }
       if (valid) { atomicAdd(&counts[0], l); return; }
   }
}
