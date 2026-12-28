//! Official books and device-local reading state, independent of deck events.
use crate::{persistent, reading::ReadingPosition};
use bridgerton::Error;
use chrono::{DateTime, Utc};
use language_utils::{
    Course, Language,
    book::{Book, BookParagraph, BookPicture},
    book_sentence::{
        BookContext, ExplainSentenceRequest, SentenceChatReply, SentenceChatRequest,
        SentenceExplanation,
    },
};
use opfs::{DirectoryHandle as _, FileHandle as _, WritableFileStream as _};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;

#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BooksCopy {
    pub title: String,
    pub home: String,
    pub contents: String,
    pub loading: String,
    pub empty: String,
    pub failed: String,
    pub previous: String,
    pub next: String,
    pub text_smaller: String,
    pub text_larger: String,
    pub appearance: String,
    pub close: String,
}
#[bridgerton::bridge]
pub fn books_copy() -> BooksCopy {
    BooksCopy {
        title: yap_i18n::tr!("books-title"),
        home: yap_i18n::tr!("common-home"),
        contents: yap_i18n::tr!("books-contents"),
        loading: yap_i18n::tr!("books-loading"),
        empty: yap_i18n::tr!("books-empty"),
        failed: yap_i18n::tr!("books-failed"),
        previous: yap_i18n::tr!("books-previous"),
        next: yap_i18n::tr!("books-next"),
        text_smaller: yap_i18n::tr!("books-text-smaller"),
        text_larger: yap_i18n::tr!("books-text-larger"),
        appearance: yap_i18n::tr!("books-appearance"),
        close: yap_i18n::tr!("common-close"),
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct CatalogRow {
    slug: String,
    title: String,
    author: String,
    cover: Option<String>,
    teaser: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Structure {
    position: usize,
    part_start: Option<usize>,
    part: Option<String>,
    /// Absent from editions cached on the device before books had pictures.
    #[serde(default)]
    pictures: Vec<BookPicture>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Edition {
    book: Book,
    structure: Vec<Structure>,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookCardView {
    pub slug: String,
    pub title: String,
    pub author: String,
    pub teaser: Option<String>,
    /// The cover image's URL, when the book has one; hosts fall back to a drawn tile.
    pub cover: Option<String>,
    /// Present once the learner has read past the book's opening.
    pub progress: Option<BookProgressView>,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookProgressView {
    /// How much of the available text is behind the learner, on a 0–100 scale.
    pub percent: f64,
    pub percent_label: String,
    pub chapter_title: String,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookSectionView {
    pub title: Option<String>,
    pub books: Vec<BookCardView>,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BooksScreenView {
    pub copy: BooksCopy,
    /// Started books, most recently read first, then the rest of the catalog.
    pub sections: Vec<BookSectionView>,
}
/// Serialized in reading events (`crate::reading`), so its shape must stay readable.
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct BookPosition {
    pub chapter: usize,
    pub paragraph: usize,
    /// UTF-16 offset into the paragraph of the page's first character, since a
    /// page can start partway through a paragraph. A page that starts with a picture
    /// counts on past the text: its length for the first picture after the paragraph,
    /// one more for the next. Absent from older events.
    #[serde(default)]
    pub offset: usize,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookTocItem {
    pub position: usize,
    pub title: String,
    pub enabled: bool,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookPartView {
    pub title: Option<String>,
    pub chapters: Vec<BookTocItem>,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookBlockView {
    pub text: Option<String>,
    /// Shown one below another after the text.
    pub pictures: Vec<BookPictureView>,
}
/// Hosts draw it `ReaderLayout::picture_scale` times this size, and hold that space from
/// the start so pages don't move when `book_picture` delivers the drawing.
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BookPictureView {
    /// For `book_picture`.
    pub key: String,
    pub width: f64,
    pub height: f64,
    pub alt: String,
    /// BCP 47 tag for `alt`, which isn't in the book's language.
    pub alt_lang: String,
}
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookReaderView {
    pub title: String,
    pub author: String,
    pub copyright: Option<String>,
    pub parts: Vec<BookPartView>,
    pub position: BookPosition,
    pub chapter_title: Option<String>,
    /// The author, plus a machine-translation note on translated chapters.
    pub byline: String,
    /// BCP 47 tag for the text, so hosts hyphenate and shape it as this language.
    pub lang: String,
    pub paragraphs: Vec<BookBlockView>,
    pub previous: Option<usize>,
    pub next: Option<usize>,
}
/// Reader-specific paper and ink, independent of the rest of the app's theme.
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReaderTheme {
    pub id: String,
    pub label: String,
    pub background: String,
    pub ink: String,
    pub muted: String,
    /// Behind the sentence the tutor is explaining: `#rrggbbaa`, so the paper shows through.
    pub highlight: String,
}

#[bridgerton::bridge]
pub fn reader_themes(dark: bool) -> Vec<ReaderTheme> {
    let palette =
        |id: &str, label: String, background: &str, ink: &str, muted: &str, highlight: &str| {
            ReaderTheme {
                id: id.into(),
                label,
                background: background.into(),
                ink: ink.into(),
                muted: muted.into(),
                highlight: highlight.into(),
            }
        };
    let paper = palette(
        "paper",
        yap_i18n::tr!("books-theme-paper"),
        "#faf9f6",
        "#292823",
        "#77746c",
        "#f2c94c59",
    );
    let night = palette(
        "night",
        yap_i18n::tr!("books-theme-night"),
        "#101010",
        "#deddd8",
        "#96948f",
        "#c9a2364d",
    );
    let mut system = if dark { night.clone() } else { paper.clone() };
    system.id = "system".into();
    system.label = yap_i18n::tr!("books-theme-system");
    vec![
        system,
        paper,
        palette(
            "sepia",
            yap_i18n::tr!("books-theme-sepia"),
            "#efe5cf",
            "#443a2c",
            "#796b56",
            "#d9a93a59",
        ),
        night,
    ]
}

/// Text sizes the reader steps through, in points (CSS pixels on web).
const TEXT_SIZES: [f64; 6] = [16.0, 18.0, 20.0, 22.0, 25.0, 28.0];
const DEFAULT_TEXT_SIZE: u32 = 2;

/// How the reader lays a chapter out on a screen, so web and iOS paginate alike.
#[bridgerton::bridge(transparent)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReaderLayout {
    /// Pages shown side by side: a two-page spread when the screen fits one.
    pub columns: u32,
    pub page_width: f64,
    pub page_height: f64,
    /// Between the pages of a spread.
    pub gap: f64,
    /// From the top of the screen to the first line, leaving room for the reader's bar.
    pub top: f64,
    pub font_size: f64,
    /// Line height as a multiple of the font size.
    pub line_height: f64,
    /// Justifying a phone-width column leaves rivers of space; ragged right reads better.
    pub justified: bool,
    /// Scales every picture alike, so lines are equally bold in all of them.
    pub picture_scale: f64,
    /// The text size step this layout uses, and the neighbouring steps if any.
    pub text_size: u32,
    pub smaller: Option<u32>,
    pub larger: Option<u32>,
}

/// `text_size` is a step the host saved earlier, or `None` for the default.
#[bridgerton::bridge]
pub fn reader_layout(width: f64, height: f64, text_size: Option<u32>) -> ReaderLayout {
    let step = text_size
        .unwrap_or(DEFAULT_TEXT_SIZE)
        .min(TEXT_SIZES.len() as u32 - 1);
    let gap = 64.0;
    let (columns, margin, max_width) = if width >= 900.0 {
        (2, 48.0, 1180.0)
    } else {
        (1, 24.0, 620.0)
    };
    let spread = (width - 2.0 * margin).min(max_width);
    let page_width = (spread - gap * (columns as f64 - 1.0)) / columns as f64;
    let page_height = (height - 144.0).max(48.0);
    ReaderLayout {
        columns,
        page_width,
        page_height,
        gap,
        top: 80.0,
        font_size: TEXT_SIZES[step as usize],
        line_height: 1.5,
        justified: page_width >= 480.0,
        // The widest picture is 320 across and the tallest 280. One that doesn't fit below
        // the text moves to the next page, so half a page is the most it can leave empty.
        picture_scale: (page_width / 320.0).min(page_height / 2.0 / 280.0),
        text_size: step,
        smaller: step.checked_sub(1),
        larger: Some(step + 1).filter(|&s| (s as usize) < TEXT_SIZES.len()),
    }
}

/// None at the very start: opening a book saves its first page, and
/// glancing at a book isn't starting it.
fn progress(book: &Book, position: &BookPosition) -> Option<BookProgressView> {
    let chapter = book
        .chapters
        .iter()
        .find(|c| c.position == position.chapter)?;
    if (position.paragraph, position.offset) == (0, 0)
        && chapter.position == book.chapters.first()?.position
    {
        return None;
    }
    let length = |paragraphs: &[BookParagraph]| -> usize {
        paragraphs
            .iter()
            .map(|p| match p {
                BookParagraph::Paragraph(text) => text.encode_utf16().count(),
                BookParagraph::SceneBreak => 0,
            })
            .sum()
    };
    let total: usize = book.chapters.iter().map(|c| length(&c.paragraphs)).sum();
    let earlier: usize = book
        .chapters
        .iter()
        .filter(|c| c.position < position.chapter)
        .map(|c| length(&c.paragraphs))
        .sum();
    let within = position.paragraph.min(chapter.paragraphs.len());
    let read = (earlier + length(&chapter.paragraphs[..within]) + position.offset).min(total);
    let percent = read as f64 / total.max(1) as f64 * 100.0;
    Some(BookProgressView {
        percent,
        percent_label: yap_i18n::tr!("books-progress", percent = format!("{percent:.0}")),
        chapter_title: chapter.title.clone(),
    })
}

/// `books` pairs each card with when it was last read.
fn sections(books: Vec<(BookCardView, Option<DateTime<Utc>>)>) -> Vec<BookSectionView> {
    let (mut started, rest): (Vec<_>, Vec<_>) = books
        .into_iter()
        .partition(|(book, _)| book.progress.is_some());
    started.sort_by_key(|(_, read_at)| std::cmp::Reverse(*read_at));
    let rest_title = (!started.is_empty()).then(|| yap_i18n::tr!("books-more"));
    [
        (Some(yap_i18n::tr!("books-continue-reading")), started),
        (rest_title, rest),
    ]
    .into_iter()
    .filter(|(_, books)| !books.is_empty())
    .map(|(title, books)| BookSectionView {
        title,
        books: books.into_iter().map(|(book, _)| book).collect(),
    })
    .collect()
}

fn reader(edition: Edition, language: Language, position: BookPosition) -> BookReaderView {
    let book = edition.book;
    let chapter = book
        .chapters
        .iter()
        .find(|c| c.position == position.chapter)
        .or(book.chapters.first());
    let position = chapter
        .map(|c| {
            if c.position == position.chapter {
                BookPosition {
                    paragraph: position.paragraph.min(c.paragraphs.len().saturating_sub(1)),
                    ..position
                }
            } else {
                BookPosition {
                    chapter: c.position,
                    ..Default::default()
                }
            }
        })
        .unwrap_or_default();
    let pictures: Vec<&BookPicture> = edition
        .structure
        .iter()
        .filter(|item| item.position == position.chapter)
        .flat_map(|item| &item.pictures)
        .collect();
    let mut parts: Vec<BookPartView> = vec![];
    let mut previous_part = None;
    for item in &edition.structure {
        if parts.is_empty() || previous_part != item.part_start {
            parts.push(BookPartView {
                title: item.part.clone(),
                chapters: vec![],
            });
        }
        previous_part = item.part_start;
        let text = book.chapters.iter().find(|c| c.position == item.position);
        parts.last_mut().unwrap().chapters.push(BookTocItem {
            position: item.position,
            title: text.map(|c| c.title.clone()).unwrap_or_else(|| {
                yap_i18n::tr!("books-section-unavailable", number = item.position + 1)
            }),
            enabled: text.is_some(),
        });
    }
    BookReaderView {
        title: book.title.clone(),
        author: book.author.clone(),
        copyright: book.copyright.clone(),
        parts,
        chapter_title: chapter.map(|c| c.title.clone()),
        byline: match chapter.filter(|c| c.machine_translated) {
            Some(_) => format!(
                "{} · {}",
                book.author,
                yap_i18n::tr!("books-machine-translated")
            ),
            None => book.author.clone(),
        },
        lang: match language {
            Language::ChineseSimplified => "zh-Hans".into(),
            Language::ChineseTraditional => "zh-Hant".into(),
            _ => language.iso_639_1().into(),
        },
        paragraphs: chapter
            .map(|c| {
                c.paragraphs
                    .iter()
                    .enumerate()
                    .map(|(index, p)| BookBlockView {
                        text: match p {
                            BookParagraph::Paragraph(text) => Some(text.clone()),
                            BookParagraph::SceneBreak => None,
                        },
                        pictures: pictures
                            .iter()
                            .filter(|picture| picture.after == index)
                            .map(|picture| BookPictureView {
                                key: picture.file.clone(),
                                width: picture.width.into(),
                                height: picture.height.into(),
                                alt: picture.alt.clone(),
                                alt_lang: "en".into(),
                            })
                            .collect(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        previous: book
            .chapters
            .iter()
            .filter(|c| c.position < position.chapter)
            .map(|c| c.position)
            .max(),
        next: book
            .chapters
            .iter()
            .filter(|c| c.position > position.chapter)
            .map(|c| c.position)
            .min(),
        position,
    }
}
fn error(e: impl std::fmt::Debug) -> Error {
    Error::new(format!("{e:?}"))
}
async fn directory() -> Result<persistent::DirectoryHandle, Error> {
    persistent::app_specific_dir()
        .await
        .map_err(error)?
        .get_directory_handle_with_options(
            "books",
            &opfs::GetDirectoryHandleOptions { create: true },
        )
        .await
        .map_err(error)
}
async fn read<T: DeserializeOwned>(key: &str) -> Option<T> {
    let bytes = directory()
        .await
        .ok()?
        .get_file_handle_with_options(key, &opfs::GetFileHandleOptions { create: false })
        .await
        .ok()?
        .read()
        .await
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}
async fn write<T: Serialize>(key: &str, value: &T) -> Result<(), Error> {
    let mut file = directory()
        .await?
        .get_file_handle_with_options(key, &opfs::GetFileHandleOptions { create: true })
        .await
        .map_err(error)?;
    let mut stream = file
        .create_writable_with_options(&opfs::CreateWritableOptions {
            keep_existing_data: false,
        })
        .await
        .map_err(error)?;
    stream
        .write_at_cursor_pos(&serde_json::to_vec(value).map_err(error)?)
        .await
        .map_err(error)?;
    stream.close().await.map_err(error)
}
fn key(language: Language, slug: &str, kind: &str) -> String {
    format!("{}-{slug}-{kind}.json", language.code())
}
async fn rpc<T: DeserializeOwned>(name: &str, body: serde_json::Value) -> Result<T, Error> {
    let config = crate::supabase::supabase_config();
    let response = fetch_happen::Client
        .post(format!("{}/rest/v1/rpc/{name}", config.supabase_url))
        .header("apikey", &config.supabase_anon_key)
        .header(
            "Authorization",
            format!("Bearer {}", config.supabase_anon_key),
        )
        .json(&body)
        .map_err(error)?
        .send()
        .await
        .map_err(error)?;
    if !response.ok() {
        return Err(Error::new(format!("Books HTTP {}", response.status())));
    }
    response.json().await.map_err(error)
}
/// The catalog and an opened book are fetched fresh, so newly published chapters and
/// corrections show up, with the cached copy serving offline. Moving between chapters
/// of an open book reads the cache.
async fn cached<T: DeserializeOwned + Serialize>(
    key: &str,
    prefer_cache: bool,
    name: &str,
    body: serde_json::Value,
) -> Result<T, Error> {
    if prefer_cache && let Some(value) = read(key).await {
        return Ok(value);
    }
    match rpc(name, body).await {
        Ok(value) => {
            write(key, &value).await?;
            Ok(value)
        }
        Err(e) => read(key).await.ok_or(e),
    }
}
pub(crate) async fn load_books(
    course: Course,
    mut positions: BTreeMap<(Language, String), ReadingPosition>,
) -> Result<BooksScreenView, Error> {
    let Course {
        target_language: language,
        native_language,
    } = course;
    let rows: Vec<CatalogRow> = cached(
        &format!("{}-{}-catalog.json", language.code(), native_language.code()),
        false,
        "book_catalog",
        serde_json::json!({"requested_language": language.code(), "native_language": native_language.code()}),
    )
    .await?;
    let books = futures::future::join_all(rows.into_iter().map(|r| {
        let reading = positions.remove(&(language, r.slug.clone()));
        async move {
            // A book started on another device isn't cached here yet, so this may
            // fetch it. Offline, it just shows without its progress.
            let progress = match &reading {
                Some(reading) => load_edition(language, &r.slug, true)
                    .await
                    .ok()
                    .and_then(|edition| progress(&edition.book, &reading.position)),
                None => None,
            };
            let card = BookCardView {
                slug: r.slug,
                title: r.title,
                author: r.author,
                // The teaser sells the book; a learner who's in it needs their place.
                teaser: r.teaser.filter(|_| progress.is_none()),
                cover: r
                    .cover
                    .map(|key| format!("{}/{key}", crate::utils::packs_origin())),
                progress,
            };
            (card, reading.map(|reading| reading.read_at))
        }
    }))
    .await;
    Ok(BooksScreenView {
        copy: books_copy(),
        sections: sections(books),
    })
}
async fn load_edition(
    language: Language,
    slug: &str,
    prefer_cache: bool,
) -> Result<Edition, Error> {
    cached(
        &key(language, slug, "edition"),
        prefer_cache,
        "book_edition",
        serde_json::json!({"requested_language": language.code(), "requested_slug": slug}),
    )
    .await
}
pub(crate) async fn load_book(
    language: Language,
    slug: String,
    position: BookPosition,
    prefer_cache: bool,
) -> Result<BookReaderView, Error> {
    let edition = load_edition(language, &slug, prefer_cache).await?;
    Ok(reader(edition, language, position))
}

/// A picture's SVG, by its `BookPictureView::key`. Keys are content-addressed, so a picture
/// is downloaded once and then kept for reading offline.
#[bridgerton::bridge]
pub async fn book_picture(key: String) -> Result<String, Error> {
    let file = key.replace('/', "-");
    if let Some(svg) = read(&file).await {
        return Ok(svg);
    }
    let svg = fetch_happen::Client
        .get(format!("{}/{key}", crate::utils::packs_origin()))
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(error)?
        .text()
        .await
        .map_err(error)?;
    write(&file, &svg).await?;
    Ok(svg)
}

pub(crate) async fn legacy_position(language: Language, slug: &str) -> BookPosition {
    // Delete this fallback once existing readers have reopened their books.
    read(&key(language, slug, "position"))
        .await
        .unwrap_or_default()
}

/// Starts the sentence tutor on a tap at a UTF-16 offset into one of the reader's paragraphs.
#[bridgerton::bridge]
pub fn book_sentence_start(
    view: BookReaderView,
    language: Language,
    native_language: Language,
    paragraph_index: usize,
    utf16_offset: u32,
) -> yap_frontend_reducers::BookSentenceStep {
    let text = |index: Option<usize>| index.and_then(|i| view.paragraphs.get(i)?.text.clone());
    let book = BookContext {
        title: view.title,
        author: view.author,
        chapter: view.chapter_title,
        previous_paragraph: text(paragraph_index.checked_sub(1)),
        next_paragraph: text(Some(paragraph_index + 1)),
    };
    let paragraph = text(Some(paragraph_index)).expect("taps land on a paragraph's text");
    yap_frontend_reducers::BookSentenceState::start(
        language,
        native_language,
        book,
        paragraph_index,
        paragraph,
        utf16_offset,
    )
}

#[bridgerton::bridge]
pub async fn explain_book_sentence(
    request: ExplainSentenceRequest,
    access_token: Option<String>,
) -> Result<SentenceExplanation, Error> {
    crate::utils::fetch_ai_json(
        fetch_happen::Method::POST,
        "/book-sentence/explain",
        Some(request),
        access_token.as_ref(),
    )
    .await
}

#[bridgerton::bridge]
pub async fn chat_book_sentence(
    request: SentenceChatRequest,
    access_token: Option<String>,
) -> Result<SentenceChatReply, Error> {
    crate::utils::fetch_ai_json(
        fetch_happen::Method::POST,
        "/book-sentence/chat",
        Some(request),
        access_token.as_ref(),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use language_utils::book::BookChapter;
    fn edition() -> Edition {
        Edition {
            book: Book {
                slug: "test".into(),
                title: "Test".into(),
                author: "George Phillies".into(),
                original_language: "eng".into(),
                copyright: None,
                chapters: [0, 2]
                    .into_iter()
                    .map(|position| BookChapter {
                        position,
                        part: None,
                        language: "fra".into(),
                        title: format!("Chapter {position}"),
                        machine_translated: true,
                        paragraphs: vec![
                            BookParagraph::Paragraph("Text".into()),
                            BookParagraph::SceneBreak,
                        ],
                    })
                    .collect(),
            },
            structure: (0..3)
                .map(|position| Structure {
                    position,
                    part_start: None,
                    part: None,
                    pictures: vec![],
                })
                .collect(),
        }
    }
    #[test]
    fn pictures_follow_their_paragraph_without_moving_the_others() {
        let mut edition = edition();
        let picture = |after, file: &str| BookPicture {
            after,
            file: file.into(),
            width: 320,
            height: 200,
            alt: "A house".into(),
        };
        edition.structure[2].pictures = vec![picture(0, "a"), picture(0, "b")];
        let keys = |chapter| {
            let position = BookPosition {
                chapter,
                ..Default::default()
            };
            reader(edition.clone(), Language::French, position)
                .paragraphs
                .iter()
                .map(|p| p.pictures.iter().map(|p| p.key.clone()).collect())
                .collect::<Vec<Vec<String>>>()
        };
        assert_eq!(keys(2), [vec!["a", "b"], vec![]]);
        assert_eq!(keys(0), [vec![], Vec::<String>::new()]);
    }
    #[test]
    fn editions_cached_before_pictures_still_read() {
        let mut cached = serde_json::to_value(edition()).unwrap();
        for item in cached["structure"].as_array_mut().unwrap() {
            item.as_object_mut().unwrap().remove("pictures").unwrap();
        }
        let edition: Edition = serde_json::from_value(cached).unwrap();
        assert!(
            edition
                .structure
                .iter()
                .all(|item| item.pictures.is_empty())
        );
    }
    #[test]
    fn edition_part_titles_are_retained() {
        let mut edition = edition();
        for chapter in &mut edition.book.chapters {
            chapter.part = Some("Première partie".into());
        }
        for item in &mut edition.structure {
            item.part = Some("Première partie".into());
            item.part_start = Some(0);
        }
        let view = reader(edition, Language::French, BookPosition::default());
        assert_eq!(view.parts.len(), 1);
        assert_eq!(view.parts[0].title.as_deref(), Some("Première partie"));
        assert!(!view.parts[0].chapters[1].enabled);
        assert_eq!(
            view.parts[0].chapters[1].title,
            "Section 2 — not yet available"
        );
    }
    #[test]
    fn progress_starts_past_the_opening_and_counts_text() {
        let book = edition().book;
        let place = |chapter, paragraph, offset| {
            progress(
                &book,
                &BookPosition {
                    chapter,
                    paragraph,
                    offset,
                },
            )
        };
        let at = |chapter, paragraph| place(chapter, paragraph, 0);
        assert!(at(0, 0).is_none());
        assert_eq!(
            place(0, 0, 2).unwrap().percent,
            25.0,
            "a page can start inside the first paragraph"
        );
        assert!(at(1, 5).is_none(), "an unavailable chapter has no place");
        let halfway = at(2, 0).unwrap();
        assert_eq!(halfway.percent_label, "50% read");
        assert_eq!(halfway.chapter_title, "Chapter 2");
        assert_eq!(at(2, 99).unwrap().percent, 100.0);
    }
    #[test]
    fn started_books_lead_most_recent_first() {
        let card = |slug: &str, started: bool, read_at: Option<i64>| {
            let progress = started.then(|| BookProgressView {
                percent: 5.0,
                percent_label: String::new(),
                chapter_title: String::new(),
            });
            (
                BookCardView {
                    slug: slug.into(),
                    title: String::new(),
                    author: String::new(),
                    teaser: None,
                    cover: None,
                    progress,
                },
                read_at.and_then(|at| DateTime::from_timestamp(at, 0)),
            )
        };
        let shown = |books| {
            sections(books)
                .into_iter()
                .map(|s| (s.title, s.books.into_iter().map(|b| b.slug).collect()))
                .collect::<Vec<(Option<String>, Vec<String>)>>()
        };
        assert_eq!(
            shown(vec![
                card("new", false, None),
                card("older", true, Some(1)),
                card("glanced", false, Some(3)),
                card("latest", true, Some(2)),
            ]),
            [
                (
                    Some("Continue reading".into()),
                    vec!["latest".into(), "older".into()]
                ),
                (
                    Some("More books".into()),
                    vec!["new".into(), "glanced".into()]
                ),
            ]
        );
        assert_eq!(
            shown(vec![card("new", false, None)]),
            [(None, vec!["new".into()])]
        );
    }
    #[test]
    fn partial_navigation_and_scene_break() {
        let view = reader(edition(), Language::French, BookPosition::default());
        assert!(!view.parts[0].chapters[1].enabled);
        assert_eq!(view.next, Some(2));
        assert_eq!(view.previous, None);
        assert_eq!(view.paragraphs[1].text, None);
        assert!(view.byline.ends_with("machine translated."));
    }
    #[test]
    fn layout_spreads_on_wide_screens_and_clamps_text_size() {
        let phone = reader_layout(390.0, 844.0, None);
        assert_eq!((phone.columns, phone.justified), (1, false));
        assert_eq!(phone.font_size, 20.0);
        let desktop = reader_layout(1280.0, 800.0, Some(99));
        assert_eq!((desktop.columns, desktop.justified), (2, true));
        assert_eq!((desktop.smaller, desktop.larger), (Some(4), None));
        assert_eq!(reader_layout(390.0, 844.0, Some(0)).smaller, None);
        for (width, height) in [
            (320.0, 568.0),
            (390.0, 844.0),
            (844.0, 390.0),
            (1920.0, 1080.0),
        ] {
            let layout = reader_layout(width, height, None);
            assert!(320.0 * layout.picture_scale <= layout.page_width);
            assert!(280.0 * layout.picture_scale <= layout.page_height / 2.0);
        }
    }
    #[test]
    fn position_clamped_and_missing_chapter_recovers() {
        let view = reader(
            edition(),
            Language::French,
            BookPosition {
                chapter: 2,
                paragraph: 99,
                offset: 0,
            },
        );
        assert_eq!(view.position.paragraph, 1);
        assert_eq!(view.previous, Some(0));
        assert_eq!(view.next, None);
        let recovered = reader(
            edition(),
            Language::French,
            BookPosition {
                chapter: 1,
                paragraph: 99,
                offset: 7,
            },
        );
        assert_eq!(recovered.position, BookPosition::default());
    }
    #[test]
    fn positions_saved_before_offsets_still_read() {
        let position: BookPosition =
            serde_json::from_str(r#"{"chapter":3,"paragraph":12}"#).unwrap();
        assert_eq!(
            position,
            BookPosition {
                chapter: 3,
                paragraph: 12,
                offset: 0
            }
        );
    }
    #[test]
    fn zero_availability_retains_structure() {
        let mut edition = edition();
        edition.book.chapters.clear();
        edition.structure[2].part_start = Some(2);
        let view = reader(edition, Language::French, BookPosition::default());
        assert_eq!(view.parts.len(), 2);
        assert_eq!(view.parts[0].chapters.len(), 2);
        assert_eq!(view.parts[1].chapters.len(), 1);
        assert!(view.parts.iter().all(|part| part.title.is_none()));
        assert!(view.chapter_title.is_none());
        assert_eq!(view.next, None);
    }
}
