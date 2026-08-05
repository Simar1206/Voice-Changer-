mod audio;

use audio::AudioEngine;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::HeapRb;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();

    let input_device = host
        .default_input_device()
        .expect("No input device available");
    let output_device = host
        .default_output_device()
        .expect("No output device available");

    let input_config = input_device.default_input_config()?;
    let output_config = output_device.default_output_config()?;

    let sample_rate = output_config.sample_rate().0;
    let input_channels = input_config.channels() as usize;
    let output_channels = output_config.channels() as usize;

    let input_stream_config: cpal::StreamConfig = input_config.into();
    let output_stream_config: cpal::StreamConfig = output_config.into();

    let latency_samples = (sample_rate as f32 * 0.025) as usize * output_channels;
    let ring = HeapRb::<f32>::new(latency_samples);
    let (mut producer, mut consumer) = ring.split();

    // 1. Setup the Engine in a Mutex
    let engine = Arc::new(Mutex::new(AudioEngine::new(
        sample_rate as f32,
        6.0,
        -33.7,
        3.0,
        -2.0,
        4.0,
    )));

    let engine_for_input = engine.clone();

    // 2. Build Input Stream (PROCESS HERE!)
    let input_stream = input_device.build_input_stream(
        &input_stream_config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            // try_lock() prevents the audio thread from freezing.
            // If the UI is holding the lock, it fails instantly instead of waiting.
            if let Ok(mut eng) = engine_for_input.try_lock() {
                for &raw_sample in data {
                    // A. Process the single Mono sample FIRST
                    let clean_sample = eng.process_sample(raw_sample);

                    // B. Duplicate the processed sample for the ring buffer
                    if input_channels == 1 && output_channels == 2 {
                        let _ = producer.push(clean_sample);
                        let _ = producer.push(clean_sample);
                    } else {
                        let _ = producer.push(clean_sample);
                    }
                }
            } else {
                // Fallback: If Mutex is locked by the UI, just pass raw audio to avoid dropouts
                for &raw_sample in data {
                    if input_channels == 1 && output_channels == 2 {
                        let _ = producer.push(raw_sample);
                        let _ = producer.push(raw_sample);
                    } else {
                        let _ = producer.push(raw_sample);
                    }
                }
            }
        },
        |err| eprintln!("Input stream error: {}", err),
        None,
    )?;

    // 3. Build Output Stream (ONLY READ HERE)
    let output_stream = output_device.build_output_stream(
        &output_stream_config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            // The output stream just blindly plays whatever is in the buffer.
            // No Mutex, no math, no processing overhead.
            for sample in data.iter_mut() {
                *sample = consumer.pop().unwrap_or(0.0);
            }
        },
        |err| eprintln!("Output stream error: {}", err),
        None,
    )?;

    input_stream.play()?;
    output_stream.play()?;

    println!("\nModular Audio Engine Running with Arc<Mutex>!");
    println!("Press Ctrl+C to exit.");

    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}
