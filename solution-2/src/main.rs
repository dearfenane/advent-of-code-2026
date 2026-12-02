use wgpu::util::DeviceExt;

fn main() {
    pollster::block_on(run());
}

async fn run() {
    let raw = std::fs::read_to_string("input.txt").unwrap();
   
    let mut input: Vec<u32> = raw.trim_end().bytes().map(|b| b as u32).collect();
    
    // because umm it said it starts with r
    input.insert(0, b'r' as u32);

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY,
        flags: Default::default(),
        memory_budget_thresholds: Default::default(),
        backend_options: Default::default(),
        display: None,
    });

    let adapter = instance.request_adapter(&Default::default()).await.unwrap();

    let (device, queue) = adapter.request_device(&Default::default()).await.unwrap();

    let output_bytes = std::mem::size_of::<u32>() as u64;

    let input_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("input"),
        contents: bytemuck::cast_slice(&input),
        usage: wgpu::BufferUsages::STORAGE,
    });

    let output_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("output"),
        size: output_bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("staging"),
        size: output_bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let counts_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("counts"),
        size: (6 * std::mem::size_of::<u32>()) as u64,
        usage: wgpu::BufferUsages::STORAGE,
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
                resource: output_buffer.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&Default::default());

    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups((input.len() as u32).div_ceil(64), 1, 1);
    }

    encoder.copy_buffer_to_buffer(&output_buffer, 0, &staging_buffer, 0, output_bytes);
    queue.submit(Some(encoder.finish()));

    staging_buffer.map_async(wgpu::MapMode::Read, .., |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

    let slice = staging_buffer.get_mapped_range(..).unwrap();
    let result: &[u32] = bytemuck::cast_slice(&slice);

    println!("Total distance: {}", result[0]);

    drop(slice);
    staging_buffer.unmap();

    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.clear_buffer(&output_buffer, 0, None);

    let count_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("count_pipeline"),
        layout: None,
        module: &shader,
        entry_point: Some("count"),
        compilation_options: Default::default(),
        cache: None,
    });

    let solve_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("solve_pipeline"),
        layout: None,
        module: &shader,
        entry_point: Some("solve_part2"),
        compilation_options: Default::default(),
        cache: None,
    });

    let bind_group2 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bind_group2"),
        layout: &count_pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: counts_buffer.as_entire_binding(),
            },
        ],
    });

     let bind_group3 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bind_group3"),
        layout: &solve_pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: counts_buffer.as_entire_binding(),
            },
        ],
    });

    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&count_pipeline);
        pass.set_bind_group(0, &bind_group2, &[]);
        pass.dispatch_workgroups((input.len() as u32).div_ceil(64), 1, 1);
    }
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&solve_pipeline);
        pass.set_bind_group(0, &bind_group3, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }

    encoder.copy_buffer_to_buffer(&output_buffer, 0, &staging_buffer, 0, output_bytes);
    queue.submit(Some(encoder.finish()));

    staging_buffer.map_async(wgpu::MapMode::Read, .., |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

    let slice = staging_buffer.get_mapped_range(..).unwrap();
    let result: &[u32] = bytemuck::cast_slice(&slice);

    println!("Part 2 distance: {}", result[0]);
}
