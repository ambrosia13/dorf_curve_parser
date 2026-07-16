#![feature(iter_array_chunks)]

use std::collections::HashMap;

use image::{ImageBuffer, Rgba};

fn main() {
    let path = std::env::args().nth(1).unwrap();
    println!("using path: {}", path);

    let text = std::fs::read_to_string(path).unwrap();

    let mut names = HashMap::<String, HashMap<usize, [Vec<f32>; 2]>>::new();

    for curve in text.lines().array_chunks::<6>() {
        let name = curve[0];

        let name_without_channel;
        let channel;

        if let Some(name) = name.strip_suffix("Red") {
            name_without_channel = name.strip_suffix("CD").unwrap_or(name).to_string();
            channel = 0;
        } else if let Some(name) = name.strip_suffix("Blue") {
            name_without_channel = name.strip_suffix("CD").unwrap_or(name).to_string();
            channel = 2;
        } else if let Some(name) = name.strip_suffix("Green") {
            name_without_channel = name.strip_suffix("CD").unwrap_or(name).to_string();
            channel = 1;
        } else {
            println!("ignoring non-channel curve: {}", name);
            continue;
        }

        let mut irradiance = vec![];
        let mut intensity = vec![];

        irradiance.extend(
            curve[3]
                .split_ascii_whitespace()
                .map(|n| n.parse::<f32>().unwrap()),
        );

        intensity.extend(
            curve[5]
                .split_ascii_whitespace()
                .map(|n| n.parse::<f32>().unwrap()),
        );

        println!("ir: {}, in: {}", irradiance.len(), intensity.len());

        names
            .entry(name_without_channel)
            .or_default()
            .insert(channel, [irradiance, intensity]);
    }

    let mut curves = names.into_iter().collect::<Vec<_>>();
    curves.sort_unstable_by_key(|(name, _)| name.to_owned());

    for (name, _) in &curves {
        println!("{}", name);
    }

    let width = 1024;
    let height = curves.len() * 3;

    let mut data: Vec<f32> = Vec::with_capacity(width * height);
    let mut i = 0;

    for curve in curves {
        println!("{} = {},", curve.0, i);

        let mut red = curve.1[&0][1].clone();
        let mut green = curve.1[&1][1].clone();
        let mut blue = curve.1[&2][1].clone();

        assert!(red.len() == 1024);
        assert!(green.len() == 1024);
        assert!(blue.len() == 1024);

        data.append(&mut red);
        data.append(&mut green);
        data.append(&mut blue);

        i += 3;
    }

    std::fs::write("dorf_curves.dat", bytemuck::cast_slice(&data)).unwrap();
}
