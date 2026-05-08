use std::io::Write;
use wayland_clipboard_listener::WlClipboardPasteStream;
use wayland_clipboard_listener::WlListenType;
use glib::home_dir;
use rusqlite::{params, Connection, Result};
use image::{ImageError, ImageReader};
use rusqlite::fallible_iterator::FallibleIterator;
use std::io::Cursor;
use glib::SeekType::Cur;

struct Clipboard {
    pub content: Option<String>,
    pub data_type: String,
    pub imagepath: Option<String>,
    pub image_thumbnail: Option<Vec<u8>>,
}

fn main() {
    if !std::fs::exists(&format!("{}/clip.txt", home_dir().display())).ok().unwrap() {
        std::fs::write(&format!("{}/clip.txt", home_dir().display()), "").expect("failed to write buffer");
    }
    let mut stream = WlClipboardPasteStream::init(WlListenType::ListenOnCopy).unwrap();
    // Note: MIME type priority is ignored when WlListenType is ListenOnSelect
    // stream.set_priority(vec![
    //     "image/jpeg".into(),
    //     "text/plain;charset=utf-8".into(),
    // ]);
    for context in stream.paste_stream().flatten() {
        println!("writing to file:");
        apphend(&context.context.context, &context).expect("Failed");
    }
}

fn apphend(paste: &Vec<u8>, format: &wayland_clipboard_listener::ClipBoardListenMessage) -> Result<(), std::io::Error> {
    if format.mime_types[0].contains(&"image".to_string()) {
        println!("image");
        write_image(paste);
        let buffer = Clipboard {
            content: None,
            data_type: "I".to_string(),
            imagepath: None,
            image_thumbnail: Some(paste.clone()),
        };
    } else if format.mime_types[0].contains(&"text/plain".to_string())  {
        println!("text");
    }
    else { println!("{:?}", format.mime_types) }
    let file = std::fs::write("/home/mika/image.png", paste);
    println!("writen: {:?}", file);
    Ok(())
}

fn write_image(image_vec: &Vec<u8>) -> Result<(), ImageError> {
    if !std::fs::exists("/home/mika/clip_images").ok().unwrap() {
        std::fs::create_dir_all("/home/mika/clip_images").expect("Failed to create directory");
    }
    let file = if std::fs::exists("/home/mika/clip_images/image.png").ok().unwrap()  && std::fs::exists("/home/mika/clip_images/image2.png")? {
        "/home/mika/clip_images/image.png"
    } else if std::fs::exists("/home/mika/clip_images/image2.png")? {
        "/home/mika/clip_images/image2.png"
    } else { "/home/mika/clip_images/image.png" };
    std::fs::File::create(file).expect("Failed to create file");

    let img = ImageReader::open(file)?.decode()?;
    println!("{:?}", img);
    img.write_to(&mut Cursor::new(&mut image_vec.clone()), image::ImageFormat::Png).expect("Failed to write image");
    img.save(file).expect("Failed to save image");

    Ok(())
}