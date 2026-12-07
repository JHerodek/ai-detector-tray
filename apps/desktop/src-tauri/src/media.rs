//! Classificação pura do tipo de mídia e limites de tamanho. Sem I/O e sem Tauri.
//!
//! Imagem e vídeo são reconhecidos por magic bytes (crate `infer`), que têm prioridade
//! sobre a extensão. Texto não tem assinatura, então usa extensão `.txt`/`.md` e conteúdo
//! UTF-8 sem bytes nulos.

use std::path::Path;

use thiserror::Error;

/// Limite de texto: 1 MiB.
pub const MAX_TEXT_BYTES: u64 = 1024 * 1024;
/// Limite de imagem: 50 MiB.
pub const MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
/// Limite de vídeo: 2 GiB.
pub const MAX_VIDEO_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Quantidade de bytes do início do arquivo usada para classificar (magic bytes ficam no início).
pub const SNIFF_LEN: usize = 8192;

const TEXT_EXTENSIONS: &[&str] = &["txt", "md"];

/// Tipo de entrada aceito pelo app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Text,
    Image,
    Video,
    Unsupported,
}

/// Erro de validação de um arquivo já classificado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MediaError {
    #[error("unsupported media type")]
    Unsupported,
    #[error("{kind:?} of {size} bytes exceeds the limit of {limit} bytes")]
    TooLarge {
        kind: MediaType,
        size: u64,
        limit: u64,
    },
}

/// Classifica pelo início do conteúdo e, para texto, pela extensão (já normalizada ou não).
///
/// Magic bytes de imagem ou vídeo vencem a extensão; um arquivo com assinatura de outro
/// formato (ex.: `MZ` de executável) é `Unsupported`, mesmo com extensão `.png`.
pub fn classify(bytes: &[u8], extension: Option<&str>) -> MediaType {
    if let Some(kind) = infer::get(bytes) {
        let mime = kind.mime_type();
        return if mime.starts_with("image/") {
            MediaType::Image
        } else if mime.starts_with("video/") {
            MediaType::Video
        } else {
            MediaType::Unsupported
        };
    }
    match extension {
        Some(ext) if is_text_extension(ext) && is_plain_text(bytes) => MediaType::Text,
        _ => MediaType::Unsupported,
    }
}

/// Extensão do caminho em minúsculas, sem o ponto (`Foto.JPG` -> `jpg`).
pub fn extension_of(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
}

/// Confere o tamanho do arquivo contra o limite do tipo. `Unsupported` sempre falha.
pub fn check_size(kind: MediaType, size: u64) -> Result<(), MediaError> {
    let limit = match kind {
        MediaType::Text => MAX_TEXT_BYTES,
        MediaType::Image => MAX_IMAGE_BYTES,
        MediaType::Video => MAX_VIDEO_BYTES,
        MediaType::Unsupported => return Err(MediaError::Unsupported),
    };
    if size > limit {
        Err(MediaError::TooLarge { kind, size, limit })
    } else {
        Ok(())
    }
}

fn is_text_extension(ext: &str) -> bool {
    TEXT_EXTENSIONS
        .iter()
        .any(|known| ext.eq_ignore_ascii_case(known))
}

/// Texto válido: sem bytes nulos e UTF-8. Um caractere cortado no fim do trecho lido é aceito.
fn is_plain_text(bytes: &[u8]) -> bool {
    if bytes.contains(&0) {
        return false;
    }
    match std::str::from_utf8(bytes) {
        Ok(_) => true,
        // `error_len() == None` significa só que o trecho terminou no meio de um caractere.
        Err(err) => err.error_len().is_none(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        MAX_IMAGE_BYTES, MAX_TEXT_BYTES, MAX_VIDEO_BYTES, MediaError, MediaType, check_size,
        classify, extension_of,
    };

    const PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, b'I', b'H', b'D', b'R',
    ];
    const JPG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10, b'J', b'F', b'I', b'F', 0];
    const WEBP: &[u8] = b"RIFF\x24\x00\x00\x00WEBPVP8 ";
    const MP4: &[u8] = &[
        0, 0, 0, 0x18, b'f', b't', b'y', b'p', b'm', b'p', b'4', b'2', 0, 0, 0, 0, b'm', b'p',
        b'4', b'2', b'i', b's', b'o', b'm',
    ];
    const EXE: &[u8] = b"MZ\x90\x00\x03\x00\x00\x00";

    #[test]
    fn classifies_plain_text_by_extension() {
        assert_eq!(classify(b"hello world", Some("txt")), MediaType::Text);
        assert_eq!(classify(b"# titulo", Some("md")), MediaType::Text);
        assert_eq!(classify("olá".as_bytes(), Some("TXT")), MediaType::Text);
    }

    #[test]
    fn text_without_text_extension_is_unsupported() {
        assert_eq!(classify(b"hello", None), MediaType::Unsupported);
        assert_eq!(classify(b"hello", Some("log")), MediaType::Unsupported);
    }

    #[test]
    fn text_extension_with_binary_content_is_unsupported() {
        assert_eq!(
            classify(&[b'a', 0, b'b'], Some("txt")),
            MediaType::Unsupported
        );
        assert_eq!(
            classify(&[0xFF, 0xFE, 0xFD], Some("txt")),
            MediaType::Unsupported
        );
    }

    #[test]
    fn utf8_character_cut_at_sniff_boundary_is_still_text() {
        // "é" é 0xC3 0xA9; o trecho lido termina depois do primeiro byte.
        let mut bytes = vec![b'a'; 10];
        bytes.push(0xC3);
        assert_eq!(classify(&bytes, Some("txt")), MediaType::Text);
    }

    #[test]
    fn classifies_images_by_magic_bytes() {
        assert_eq!(classify(PNG, Some("png")), MediaType::Image);
        assert_eq!(classify(JPG, Some("jpg")), MediaType::Image);
        assert_eq!(classify(WEBP, Some("webp")), MediaType::Image);
    }

    #[test]
    fn classifies_video_by_magic_bytes() {
        assert_eq!(classify(MP4, Some("mp4")), MediaType::Video);
    }

    #[test]
    fn magic_bytes_win_over_extension() {
        assert_eq!(classify(PNG, Some("txt")), MediaType::Image);
        assert_eq!(classify(EXE, Some("png")), MediaType::Unsupported);
    }

    #[test]
    fn executable_and_empty_input_are_unsupported() {
        assert_eq!(classify(EXE, Some("exe")), MediaType::Unsupported);
        assert_eq!(classify(EXE, None), MediaType::Unsupported);
        assert_eq!(classify(&[], None), MediaType::Unsupported);
        assert_eq!(classify(&[], Some("txt")), MediaType::Text);
    }

    #[test]
    fn extension_is_lowercased_and_missing_is_none() {
        assert_eq!(
            extension_of(Path::new(r"C:\fotos\Foto.JPG")).as_deref(),
            Some("jpg")
        );
        assert_eq!(extension_of(Path::new("a.tar.gz")).as_deref(), Some("gz"));
        assert_eq!(extension_of(Path::new("semextensao")), None);
    }

    #[test]
    fn size_limits_accept_the_limit_and_reject_one_byte_more() {
        assert_eq!(check_size(MediaType::Text, MAX_TEXT_BYTES), Ok(()));
        assert_eq!(
            check_size(MediaType::Text, MAX_TEXT_BYTES + 1),
            Err(MediaError::TooLarge {
                kind: MediaType::Text,
                size: MAX_TEXT_BYTES + 1,
                limit: MAX_TEXT_BYTES,
            })
        );
        assert_eq!(check_size(MediaType::Image, MAX_IMAGE_BYTES), Ok(()));
        assert!(matches!(
            check_size(MediaType::Image, MAX_IMAGE_BYTES + 1),
            Err(MediaError::TooLarge { limit, .. }) if limit == MAX_IMAGE_BYTES
        ));
        assert_eq!(check_size(MediaType::Video, MAX_VIDEO_BYTES), Ok(()));
        assert!(matches!(
            check_size(MediaType::Video, MAX_VIDEO_BYTES + 1),
            Err(MediaError::TooLarge { limit, .. }) if limit == MAX_VIDEO_BYTES
        ));
    }

    #[test]
    fn unsupported_always_fails_size_check() {
        assert_eq!(
            check_size(MediaType::Unsupported, 0),
            Err(MediaError::Unsupported)
        );
    }
}
