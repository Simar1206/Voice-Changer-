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

    // 1. Get the hardware's exact supported native defaults
    let input_config = input_device.default_input_config()?;
    let output_config = output_device.default_output_config()?;

    println!(
        "Input: {} Hz, {} channels",
        input_config.sample_rate().0,
        input_config.channels()
    );
    println!(
        "Output: {} Hz, {} channels",
        output_config.sample_rate().0,
        output_config.channels()
    );

    let input_channels = input_config.channels() as usize;
    let output_channels = output_config.channels() as usize;

    // 2. Convert to standard StreamConfig for CPAL
    let input_stream_config: cpal::StreamConfig = input_config.into();
    let output_stream_config: cpal::StreamConfig = output_config.into();

    // 3. Size the ring buffer for ~25ms latency using output channels
    let sample_rate = output_stream_config.sample_rate.0;
    let latency_samples = (sample_rate as f32 * 0.025) as usize * output_channels;

    let ring = HeapRb::<f32>::new(latency_samples);
    let (mut producer, mut consumer) = ring.split();

    // 4. Build Input Stream
    let input_stream = input_device.build_input_stream(
        &input_stream_config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            if input_channels == 1 && output_channels == 2 {
                // If mic is Mono and headphones are Stereo, duplicate each sample for Left & Right
                for &sample in data {
                    let _ = producer.push(sample);
                    let _ = producer.push(sample);
                }
            } else {
                for &sample in data {
                    let _ = producer.push(sample);
                }
            }
        },
        |err| eprintln!("Input stream error: {}", err),
        None,
    )?;

    // 5. Build Output Stream
    let output_stream = output_device.build_output_stream(
        &output_stream_config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for sample in data.iter_mut() {
                *sample = consumer.pop().unwrap_or(0.0);
            }
        },
        |err| eprintln!("Output stream error: {}", err),
        None,
    )?;

    // 6. Play streams
    input_stream.play()?;
    output_stream.play()?;

    println!("\nStreaming USB mic to speaker... Press Ctrl+C to stop.");

    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}