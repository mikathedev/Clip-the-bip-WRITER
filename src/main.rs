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
    pub image: Option<Vec<u8>>,
    pub imaget: Option<Vec<u8>>,
}

fn main() {
    if !std::fs::exists(&format!("{}/clip.txt", home_dir().display())).ok().unwrap() {
        std::fs::write(&format!("{}/clip.txt", home_dir().display()), "").expect("failed to write buffer");
    }
    let mut stream = WlClipboardPasteStream::init(WlListenType::ListenOnCopy).unwrap();

    for context in stream.paste_stream().flatten() {
        println!("writing to file:");
        apphend(&context.context.context, &context).expect("Failed");
    }
}

fn apphend(paste: &Vec<u8>, format: &wayland_clipboard_listener::ClipBoardListenMessage) -> Result<(), std::io::Error> {
    let conn = Connection::open("/home/mika/.config/clips.db").unwrap();
    conn.execute_batch("
    CREATE TABLE IF NOT EXISTS clipboard (
        id INTEGER PRIMARY KEY,
        data_type TEXT NOT NULL,
        content TEXT,
        imagep BLOB,
        imaget BLOB
    )
").map_err(|x|println!("error: {x}")).unwrap();
    if format.mime_types[0].contains(&"image".to_string()) {
        println!("image");
        let buffer = Clipboard {
            content: None,
            data_type: "I".to_string(),
            image: Some(paste.clone()),
            imaget: Some(dumb_down_image(&paste.clone()).ok().unwrap()),
        };

        conn.execute(
            "INSERT INTO clipboard (data_type, content, imagep, imaget) VALUES (?1, ?2, ?3, ?4)",
            params![buffer.data_type, buffer.content, buffer.image, buffer.imaget],
        ).unwrap();

        let debug = conn.query_row("SELECT * FROM clipboard", params![], |row| {
            println!("{:?}", row);
            Ok(())
        });

        println!("{:?}", debug)
    } else if format.mime_types[0].contains(&"text/plain".to_string())  {
        println!("text: {:?}", paste);

        let buffer = Clipboard {
            content: Some(String::from_utf8(paste.clone()).unwrap_or("err".parse().unwrap())),
            data_type: "T".to_string(),
            image: None,
            imaget: None,
        };

        conn.execute(
            "INSERT INTO clipboard (data_type, content, imagep, imaget) VALUES (?1, ?2, ?3, ?4)",
            params![buffer.data_type, buffer.content, buffer.image, buffer.imaget],
        ).unwrap();
    }
    else { println!("{:?}", format.mime_types) }
    let file = std::fs::write("/home/mika/image.png", paste);
    println!("writen: {:?}", file);
    Ok(())
}

fn dumb_down_image(image_vec: &Vec<u8>) -> Result<Vec<u8>, ImageError> {
    let img = ImageReader::new(Cursor::new(image_vec))
        .with_guessed_format()?
        .decode()?;
    let t = img.resize(400, 400, image::imageops::FilterType::Nearest);
    let mut thumb: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    t.write_to(&mut thumb, image::ImageFormat::Png).ok().unwrap();

    Ok(thumb.into_inner())
}