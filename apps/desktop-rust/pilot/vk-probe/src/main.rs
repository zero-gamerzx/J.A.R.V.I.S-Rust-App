use ash::{khr, vk};
use std::{
    ptr::null_mut,
    time::{Duration, Instant},
};
use windows_sys::Win32::{System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*};

fn pump(ms: u64) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(ms) {
        // SAFETY: dispatch messages on the thread owning this diagnostic window.
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn main() {
    let show = std::env::args().any(|a| a == "--present");
    // SAFETY: the window remains alive through surface destruction. All submissions
    // are serialized and idle before their associated Vulkan objects are destroyed.
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let hwnd = CreateWindowExW(
            0,
            windows_sys::w!("STATIC"),
            windows_sys::w!("Vulkan resize diagnostic"),
            WS_POPUP | WS_VISIBLE,
            40,
            40,
            400,
            620,
            null_mut(),
            null_mut(),
            module,
            std::ptr::null(),
        );
        assert!(!hwnd.is_null());
        let entry = ash::Entry::load().unwrap();
        let exts = [
            khr::surface::NAME.as_ptr(),
            khr::win32_surface::NAME.as_ptr(),
        ];
        let instance = entry
            .create_instance(
                &vk::InstanceCreateInfo::default().enabled_extension_names(&exts),
                None,
            )
            .unwrap();
        let wsi = khr::surface::Instance::new(&entry, &instance);
        let surface = khr::win32_surface::Instance::new(&entry, &instance)
            .create_win32_surface(
                &vk::Win32SurfaceCreateInfoKHR::default()
                    .hwnd(hwnd as isize)
                    .hinstance(module as isize),
                None,
            )
            .unwrap();
        let gpu = instance.enumerate_physical_devices().unwrap()[0];
        let family = instance
            .get_physical_device_queue_family_properties(gpu)
            .iter()
            .enumerate()
            .position(|(i, q)| {
                q.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                    && wsi
                        .get_physical_device_surface_support(gpu, i as u32, surface)
                        .unwrap()
            })
            .unwrap() as u32;
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&[1.])];
        let device = instance
            .create_device(
                gpu,
                &vk::DeviceCreateInfo::default()
                    .queue_create_infos(&queues)
                    .enabled_extension_names(&[khr::swapchain::NAME.as_ptr()]),
                None,
            )
            .unwrap();
        let queue = device.get_device_queue(family, 0);
        let api = khr::swapchain::Device::new(&instance, &device);
        let fmt = wsi
            .get_physical_device_surface_formats(gpu, surface)
            .unwrap()[0];
        let pool = device
            .create_command_pool(
                &vk::CommandPoolCreateInfo::default().queue_family_index(family),
                None,
            )
            .unwrap();
        let start = Instant::now();
        use windows::{core::Interface, Win32::Graphics::Dxgi::*};
        let factory: IDXGIFactory1 = CreateDXGIFactory1().unwrap();
        let adapter: IDXGIAdapter3 = factory.EnumAdapters1(0).unwrap().cast().unwrap();
        let desc = adapter.GetDesc1().unwrap();
        let props = instance.get_physical_device_properties(gpu);
        assert_eq!(
            (desc.VendorId, desc.DeviceId),
            (props.vendor_id, props.device_id)
        );
        let sample = |stage: &str, cycle: i32| {
            let mut local = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            let mut other = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
            adapter
                .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut local)
                .unwrap();
            adapter
                .QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, &mut other)
                .unwrap();
            println!(
                "{:.3},{},{},{},{}",
                start.elapsed().as_secs_f64(),
                stage,
                cycle,
                local.CurrentUsage,
                other.CurrentUsage
            );
        };
        println!("seconds,stage,cycle,local,nonlocal");
        sample("start", 0);
        pump(1800);
        for cycle in 1..=7 {
            for (w, h) in [(400, 620), (900, 670), (1024, 720), (1280, 800)] {
                assert_ne!(
                    SetWindowPos(
                        hwnd,
                        null_mut(),
                        40,
                        40,
                        w,
                        h,
                        SWP_NOACTIVATE | SWP_NOZORDER
                    ),
                    0
                );
                pump(50);
                let caps = wsi
                    .get_physical_device_surface_capabilities(gpu, surface)
                    .unwrap();
                assert_eq!(
                    caps.current_extent,
                    vk::Extent2D {
                        width: w as u32,
                        height: h as u32
                    }
                );
                let chain = api
                    .create_swapchain(
                        &vk::SwapchainCreateInfoKHR::default()
                            .surface(surface)
                            .min_image_count(caps.min_image_count.max(2))
                            .image_format(fmt.format)
                            .image_color_space(fmt.color_space)
                            .image_extent(caps.current_extent)
                            .image_array_layers(1)
                            .image_usage(
                                vk::ImageUsageFlags::COLOR_ATTACHMENT
                                    | vk::ImageUsageFlags::TRANSFER_DST,
                            )
                            .pre_transform(caps.current_transform)
                            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
                            .present_mode(vk::PresentModeKHR::FIFO)
                            .clipped(true),
                        None,
                    )
                    .unwrap();
                let images = api.get_swapchain_images(chain).unwrap();
                if show {
                    let fence = device.create_fence(&Default::default(), None).unwrap();
                    let (i, _) = api
                        .acquire_next_image(chain, u64::MAX, vk::Semaphore::null(), fence)
                        .unwrap();
                    device.wait_for_fences(&[fence], true, u64::MAX).unwrap();
                    device.destroy_fence(fence, None);
                    let cb = device
                        .allocate_command_buffers(
                            &vk::CommandBufferAllocateInfo::default()
                                .command_pool(pool)
                                .command_buffer_count(1),
                        )
                        .unwrap()[0];
                    device
                        .begin_command_buffer(cb, &Default::default())
                        .unwrap();
                    let range = vk::ImageSubresourceRange::default()
                        .aspect_mask(vk::ImageAspectFlags::COLOR)
                        .layer_count(1)
                        .level_count(1);
                    let image = images[i as usize];
                    let barrier = vk::ImageMemoryBarrier::default()
                        .image(image)
                        .subresource_range(range)
                        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED);
                    let transfer = vk::ImageLayout::TRANSFER_DST_OPTIMAL;
                    device.cmd_pipeline_barrier(
                        cb,
                        vk::PipelineStageFlags::TOP_OF_PIPE,
                        vk::PipelineStageFlags::TRANSFER,
                        Default::default(),
                        &[],
                        &[],
                        &[barrier
                            .new_layout(transfer)
                            .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
                    );
                    device.cmd_clear_color_image(
                        cb,
                        image,
                        transfer,
                        &vk::ClearColorValue {
                            float32: [0.01, 0.02, 0.03, 1.],
                        },
                        &[range],
                    );
                    device.cmd_pipeline_barrier(
                        cb,
                        vk::PipelineStageFlags::TRANSFER,
                        vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                        Default::default(),
                        &[],
                        &[],
                        &[barrier
                            .old_layout(transfer)
                            .new_layout(vk::ImageLayout::PRESENT_SRC_KHR)
                            .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)],
                    );
                    device.end_command_buffer(cb).unwrap();
                    device
                        .queue_submit(
                            queue,
                            &[vk::SubmitInfo::default().command_buffers(&[cb])],
                            vk::Fence::null(),
                        )
                        .unwrap();
                    device.queue_wait_idle(queue).unwrap();
                    device.free_command_buffers(pool, &[cb]);
                    api.queue_present(
                        queue,
                        &vk::PresentInfoKHR::default()
                            .swapchains(&[chain])
                            .image_indices(&[i]),
                    )
                    .unwrap();
                }
                pump(350);
                sample("live", cycle);
                device.device_wait_idle().unwrap();
                api.destroy_swapchain(chain, None);
            }
            sample("released", cycle);
        }
        pump(2000);
        device.destroy_command_pool(pool, None);
        device.destroy_device(None);
        wsi.destroy_surface(surface, None);
        instance.destroy_instance(None);
        pump(3000);
        sample("destroyed", 8);
        DestroyWindow(hwnd);
    }
}
