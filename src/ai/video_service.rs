use anyhow::{anyhow, Result};

use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub struct VideoService;


fn get_duration_seconds(
        video_path: &str,
    ) -> Result<f64> {

        let output =
            std::process::Command::new("ffprobe")
                .args([
                    "-v",
                    "error",
                    "-show_entries",
                    "format=duration",
                    "-of",
                    "default=noprint_wrappers=1:nokey=1",
                    video_path,
                ])
                .output()?;

        let duration =
            String::from_utf8_lossy(
                &output.stdout
            )
            .trim()
            .parse::<f64>()?;

        Ok(duration)
    }
impl VideoService {

    fn frame_directory(
        video_path: &str,
    ) -> PathBuf {

        let hash =
            format!(
                "{:x}",
                md5::compute(video_path)
            );

        let dir =
            PathBuf::from("storage")
                .join("frames")
                .join(hash);

        fs::create_dir_all(&dir)
            .ok();

        dir
    }

    

    pub fn extract_keyframes(
        video_path: &str,
    ) -> Result<Vec<String>> {

        let duration =
            get_duration_seconds(
                video_path
            )?;

        let output_dir =
            Self::frame_directory(
                video_path
            );

        let positions = vec![
            0.0,
            0.25,
            0.50,
            0.75,
            0.95,
        ];

        let mut frames =
            Vec::new();

        for (index, ratio)
            in positions.iter().enumerate()
        {

            let timestamp =
                duration * ratio;

            let frame_path =
                output_dir.join(
                    format!(
                        "frame_{:02}.jpg",
                        index + 1
                    )
                );

            let status =
                Command::new("ffmpeg")
                    .args([
                        "-y",
                        "-ss",
                        &timestamp.to_string(),
                        "-i",
                        video_path,
                        "-frames:v",
                        "1",
                    ])
                    .arg(&frame_path)
                    .status()?;

            if status.success() {

                frames.push(
                    frame_path
                        .to_string_lossy()
                        .to_string()
                );
            }
        }

        Ok(frames)
    }
}