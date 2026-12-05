use wgpu::util::DeviceExt;

fn main() {
    pollster::block_on(run());
}

async fn run() {
    let raw = std::fs::read_to_string("input.txt").unwrap();
    
    let mut input: Vec<[u32; 4]> = raw
    .split('[')
    .filter_map(|x| {
        let clean = x.trim().trim_end_matches(']');
        if clean.is_empty() { None } else { Some(clean) }
    })
    .map(|token| match token {
        "oct" => [4, 0, 0, 0],
        "bksp" => [5, 0, 0, 0],
        _ if token.contains("->") => {
            let (a, b) = token.split_once("->").unwrap();
            [3, a.parse().unwrap(), b.parse().unwrap(), 0]
        }
        _ if token.starts_with('*') => [1, token[1..].parse().unwrap(), 0, 0],
        _ if token.starts_with('/') => [2, token[1..].parse().unwrap(), 0, 0],
        _ => [0, token.parse().unwrap(), 0, 0],
    })
    .collect();

    input.push([99, 0, 0, 0]);
    
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        flags: Default::default(),
        memory_budget_thresholds: Default::default(),
        backend_options: Default::default(),
        display: None,
    });

    let adapter = instance.request_adapter(&Default::default()).await.unwrap();

    let (device, queue) = adapter.request_device(&Default::default()).await.unwrap();

    let storage_bytes = (1_000_000 * std::mem::size_of::<u32>()) as u64;

    let input_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("input"),
        contents: bytemuck::cast_slice(&input),
        usage: wgpu::BufferUsages::STORAGE,
    });

    let storage_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("storage"),
        size: storage_bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let result_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("result"),
        size: (2 * std::mem::size_of::<u32>()) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    let staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("staging"),
        size: (2 * std::mem::size_of::<u32>()) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("compute shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("./shader.wgsl").into()),
    });
    
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("pipeline"),
        layout: None,
        module: &shader,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });

    let pipeline2 = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("pipeline"),
        layout: None,
        module: &shader,
        entry_point: Some("sum_counts"),
        compilation_options: Default::default(),
        cache: None,
    });
    
    let pipeline3 = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("pipeline3"),
        layout: None,
        module: &shader,
        entry_point: Some("bfs_step"),
        compilation_options: Default::default(),
        cache: None,
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bind_group"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: storage_buffer.as_entire_binding(),
            },
        ],
    });

    let bind_group2 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bind_group2"),
        layout: &pipeline2.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: storage_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: result_buffer.as_entire_binding(),
            },
        ],
    });

    let bind_group3 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bind_group3"),
        layout: &pipeline3.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: storage_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: result_buffer.as_entire_binding(),
            },
        ],
    });


    let mut encoder = device.create_command_encoder(&Default::default());

    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        let total_combos = (input.len() as u32).pow(3);
        pass.dispatch_workgroups(total_combos.div_ceil(64), 1, 1);
    }

    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline2);
        pass.set_bind_group(0, &bind_group2, &[]);
        let num_slots = 1_000_000u32;
        pass.dispatch_workgroups(num_slots.div_ceil(64), 1, 1);
    }

    encoder.copy_buffer_to_buffer(&result_buffer, 0, &staging_buffer, 0, (2 * std::mem::size_of::<u32>()) as u64);
    queue.submit(Some(encoder.finish()));

    staging_buffer.map_async(wgpu::MapMode::Read, .., |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

    let slice = staging_buffer.get_mapped_range(..).unwrap();
    let counts: &[u32] = bytemuck::cast_slice(&slice);

    println!("Part 1: {}", counts[0]);

    drop(slice);
    staging_buffer.unmap();
    
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.clear_buffer(&storage_buffer, 0, None);
    queue.submit(Some(encoder.finish()));
    queue.write_buffer(&storage_buffer, 0, bytemuck::bytes_of(&1u32));

    loop {
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.clear_buffer(&result_buffer, 0, None);

        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline3);
            pass.set_bind_group(0, &bind_group3, &[]);
            pass.dispatch_workgroups(10_000u32.div_ceil(64), 1, 1);
        }

        encoder.copy_buffer_to_buffer(&result_buffer, 0, &staging_buffer, 0, 8);
        queue.submit(Some(encoder.finish()));

        staging_buffer.map_async(wgpu::MapMode::Read, .., |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

        let changed = {
            let slice = staging_buffer.get_mapped_range(..).unwrap();
            let data: &[u32] = bytemuck::cast_slice(&slice);
            data[0]
        };
        staging_buffer.unmap();

        if changed == 0 {
            break;
        }
    }

    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.clear_buffer(&result_buffer, 0, None);

    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline2);
        pass.set_bind_group(0, &bind_group2, &[]);
        pass.dispatch_workgroups(10_000u32.div_ceil(64), 1, 1);
    }

    encoder.copy_buffer_to_buffer(&result_buffer, 0, &staging_buffer, 0, 8);
    queue.submit(Some(encoder.finish()));

    staging_buffer.map_async(wgpu::MapMode::Read, .., |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

    let slice = staging_buffer.get_mapped_range(..).unwrap();
    let counts: &[u32] = bytemuck::cast_slice(&slice);

    println!("Part 2: {}", counts[0]);
}
