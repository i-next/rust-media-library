/* use crate::ai::service::LmStudioService; */
use crate::ai::video_service::VideoService;

pub async fn test_lmstudio() {
    match VideoService::extract_keyframes(
        r"D:\IA\output\sd1.5\Band of bastards - sc4 720p.mkv"
    )
    {
        Ok(frames) => {

            println!(
                "Frames: {:?}",
                frames
            );
        }

        Err(error) => {

            eprintln!(
                "Erreur vidéo: {}",
                error
            );
        }
    }
    /* match LmStudioService::analyze_image(
        r"D:\IA\output\ComfyUI_Image_00101_.png"
    )
    .await {

        Ok(result) => {

            println!("=================");

            println!("{:#?}", result);

            println!("=================");
        }

        Err(error) => {

            eprintln!(
                "LM Studio error: {}",
                error
            );
        }
    } */
}
