@group(0) @binding(0) var<storage, read> input: array<vec4<u32>>;
@group(0) @binding(1) var<storage, read_write> counts: array<atomic<u32>>;
@group(0) @binding(2) var<storage, read_write> total_sum: array<atomic<u32>>;

fn step_instruction(i: u32, val: ptr<function, u32>) {
    let instr = input[i];
    let op = instr.x;
    let a = instr.y;
    let b = instr.z;

    switch op {
        case 0u: {
            *val = (*val * 10u) + a;
	}
        case 1u: {
            *val *= a;
	}
        case 2u: {
            *val /= a;
	}
        case 3u: {
	    if (*val == 0u) {
                if (a == 0u) {
                    *val = b;
                }
            } else {
                let original = *val;
                for (var i = 1u; i <= original; i *= 10u) {
                    let divided: u32 = original / i;
                    let digit: u32 = divided % 10u;
                    if (digit == a) {
                        if (b >= a) {
                            *val += (b - a) * i;
                        } else {
                            *val -= (a - b) * i;
                        }
                    }
                    if (i > original / 10u) {
                        break;
                    }
                }
            }
	}
        case 4u: {
            var n = *val;
            var res = 0u;
            var place = 1u;
            while (n > 0u) {
                res += (n % 8u) * place;
                place *= 10u;
                n /= 8u;
            }
            *val = res;
	}
        case 5u: {
             *val /= 10u;
	}
        default: {}
    }
}

@compute @workgroup_size(64)
fn sum_counts(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= arrayLength(&counts)) {
        return;
    }

    if (atomicLoad(&counts[i]) != 0u) {
       atomicAdd(&total_sum[0], i); 
    }
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = arrayLength(&input);
    let len1 = n;
    let len2 = n * n;
    let len3 = n * n * n;
    let total = len1 + len2 + len3;

    if (id.x >= total) {
        return;
    }

   var val = 0u;
    var tmp = id.x;

    for (var step = 0u; step < 3u; step++) {
        step_instruction(tmp % n, &val);
        tmp /= n;
    }

    if (val < arrayLength(&counts)) {
        atomicStore(&counts[val], 1u);
    }
}

@compute @workgroup_size(64)
fn bfs_step(@builtin(global_invocation_id) id: vec3<u32>) {
   if (id.x >= 10000u) { return; }

   if (atomicLoad(&counts[id.x]) != 1u) {
      return;
   }

   atomicStore(&counts[id.x], 2u);

   let num_buttons = arrayLength(&input);
   for (var btn = 0u; btn < num_buttons; btn++) {
        var next_val = id.x;
        step_instruction(btn, &next_val);

        if (next_val <= 9999u && next_val != id.x) {
            let res = atomicCompareExchangeWeak(&counts[next_val], 0u, 1u);
            if (res.exchanged) {
                atomicStore(&total_sum[0], 1u);
            }
        }
    }
}
