use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::HeapRb;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();

    let input_device = host
        .default_input_device()
        .expect("No input device available");
    let output_device = host
        .default_output_device()
        .expect("No output device available");

    println!("Input Device: {}", input_device.name()?);
    println!("Output Device: {}", output_device.name()?);

    let sample_rate = cpal::SampleRate(48000);
    let buffer_size = cpal::BufferSize::Fixed(256);

    let stream_config = cpal::StreamConfig {
        channels: 1,
        sample_rate,
        buffer_size,
    };

    // Calculate buffer size for ~20ms latency
    let latency_samples = (sample_rate.0 as f32 * 0.020) as usize;

    // Use HeapRb instead of RingBuffer
    let ring = HeapRb::<f32>::new(latency_samples);
    let (mut producer, mut consumer) = ring.split();

    // Input Stream (Mic -> Ring Buffer)
    let input_stream = input_device.build_input_stream(
        &stream_config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            for &sample in data {
                let _ = producer.push(sample);
            }
        },
        |err| eprintln!("Input stream error: {}", err),
        None,
    )?;

    // Output Stream (Ring Buffer -> Speaker)
    let output_stream = output_device.build_output_stream(
        &stream_config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for sample in data.iter_mut() {
                *sample = consumer.pop().unwrap_or(0.0);
            }
        },
        |err| eprintln!("Output stream error: {}", err),
        None,
    )?;

    input_stream.play()?;
    output_stream.play()?;

    println!("\nStreaming mic to speaker... Press Ctrl+C to stop.");

    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}