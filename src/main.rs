use std::sync::Arc;
use anyhow::{bail, Result};

mod machine;
mod ui;

use machine::Chip8Machine;
use ui::Ui;

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {:?}", err);
        usage();
        std::process::exit(1);
    }
}

fn usage() {
    eprintln!("Usage:");
    eprintln!("chip8emu <rom_path>");
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        bail!("Unknown syntax of arguments");
    }
    
    let rom_path = &args[1];
    let rom_bytes = std::fs::read(rom_path)?;
    let mut machine = Chip8Machine::new(&rom_bytes)?;
    let mut ui = Ui::new();
    
    let event_loop = winit::event_loop::EventLoop::new()?;
    let window = Arc::new(winit::window::WindowBuilder::new()
        .with_title("CHIP-8 Emulator")
        .with_inner_size(winit::dpi::LogicalSize::new(1024.0, 768.0))
        .build(&event_loop)?);

    let mut imgui = imgui::Context::create();
    let mut platform = imgui_winit_support::WinitPlatform::init(&mut imgui);
    platform.attach_window(imgui.io_mut(), &window, imgui_winit_support::HiDpiMode::Default);

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        flags: Default::default(),
        memory_budget_thresholds: Default::default(),
        backend_options: Default::default(),
        display: None,
    });
    let surface = instance.create_surface(&window)?;

    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: Some(&surface),
    })).expect("Can not found a suitable GPU adapter.");

    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("CHIP-8 Emulator Wgpu Device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: Default::default(),
            trace: wgpu::Trace::Off,
        },
    )).expect("Can not create device and queue.");

    let surface_caps = surface.get_capabilities(&adapter);
    let surface_format = surface_caps.formats[0];
    let size = window.inner_size();
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: surface_format,
        width: size.width,   // 🌟 必须有真实的宽度
        height: size.height, // 🌟 必须有真实的高度
        present_mode: wgpu::PresentMode::Fifo, // 垂直同步
        desired_maximum_frame_latency: 2,
        alpha_mode: surface_caps.alpha_modes[0],
        view_formats: vec![],
    };
    surface.configure(&device, &config);

    let mut renderer = imgui_wgpu::Renderer::new(
        &mut imgui,
        &device,
        &queue,
        imgui_wgpu::RendererConfig {
            texture_format: surface_format,
            ..Default::default()
        },
    );

    let window_for_loop = window.clone();
    event_loop.run(move |event, window_target| {
        platform.handle_event(imgui.io_mut(), &window_for_loop, &event);

        match event {
            winit::event::Event::WindowEvent { event, window_id } if window_id == window_for_loop.id() => {
                match event {
                    winit::event::WindowEvent::CloseRequested => {
                        window_target.exit();
                    }
                    winit::event::WindowEvent::Resized(new_size) => {
                        if new_size.width > 0 && new_size.height > 0 {
                            let mut next_config = config.clone();
                            next_config.width = new_size.width;
                            next_config.height = new_size.height;
                            
                            surface.configure(&device, &next_config);
                        }
                    }
                    winit::event::WindowEvent::RedrawRequested => {
                        let io = imgui.io_mut();
                        platform.prepare_frame(io, &window_for_loop).unwrap();
                        
                        let ui = imgui.frame();
                        ui.text("Hello, ImGui with Winit 0.29!");

                        platform.prepare_render(ui, &window_for_loop);
                        let draw_data = imgui.render();
                        match surface.get_current_texture() {
                            wgpu::CurrentSurfaceTexture::Success(output_texture) => {
                                let view = output_texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
                                let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                                    label: Some("Render Encoder"),
                                });

                                {
                                    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                                        label: Some("Main Render Pass"),
                                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                            view: &view,
                                            depth_slice: None,
                                            resolve_target: None,
                                            ops: wgpu::Operations {
                                                // 🌟 这里设置背景底色：深灰色 [0.1, 0.1, 0.1, 1.0]
                                                load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.1, g: 0.1, b: 0.1, a: 1.0 }),
                                                store: wgpu::StoreOp::Store,
                                            },
                                        })],
                                        depth_stencil_attachment: None,
                                        timestamp_writes: None,
                                        occlusion_query_set: None,
                                        multiview_mask: None,
                                    });

                                    renderer.render(draw_data, &queue, &device, &mut rpass).expect("Rendering failed");
                                }

                                queue.submit(std::iter::once(encoder.finish()));
                                output_texture.present();
                            }
                            _ => {
                            }
                        }
                    }
                    _ => {}
                }
            }
            winit::event::Event::AboutToWait => {
                window_for_loop.request_redraw();
            }
            _ => {}
        }
    })?;

    Ok(())
}
