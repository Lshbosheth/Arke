//! Which icon a file gets, by extension: the picture ([`Art`]) and, for pictures that formats
//! share and people still tell apart (source code, archives), the few letters on it or its color
//! (#205, #500, #908, #1310). The pictures themselves are drawn by the UI (`arke_ui::file_art`).
//!
//! The kinds in [`FileKind`] say what Arke can do with a file; many formats that share a kind are
//! told apart here (a zip from a rar, TypeScript from Python, Markdown from plain text), and some
//! that have no kind get a picture too (e-books, subtitles, databases). Arke's icon never depends
//! on what is installed; the program that opens a file is the badge's to say (#280).

use crate::filetype::FileKind;

/// A picture of the set, named after its SVG files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "each variant is named after what it shows")]
pub enum Art {
    Doc,
    Sheet,
    Slides,
    Pdf,
    Text,
    Log,
    Markdown,
    Csv,
    Ebook,
    Photo,
    Raw,
    Vector,
    Layers,
    Video,
    Subtitle,
    Audio,
    Playlist,
    /// In the format's color.
    Archive,
    Disk,
    /// With the language's letters, in its color.
    Code,
    /// With the format's letters, in its color.
    Data,
    Config,
    /// With the shell's letters, in its color.
    Script,
    App,
    Installer,
    Library,
    Android,
    Font,
    Link,
    Database,
    Mail,
    Calendar,
    Contact,
    Torrent,
    Key,
    Partial,
    Registry,
    Model,
    Cad,
    /// A type nobody here knows: a page with the extension on it.
    Unknown,
    /// A file without an extension: a plain page.
    Blank,
}

/// Up to four letters written on an icon.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Label([u8; 4]);

impl Label {
    /// `text`'s first four characters in capitals; nothing when it holds one the icons have no
    /// letter for (the set has A-Z, 0-9 and a few signs of programming languages).
    #[must_use]
    pub fn new(text: &str) -> Self {
        let mut out = [0u8; 4];
        for (slot, c) in out.iter_mut().zip(text.bytes()) {
            if !(c.is_ascii_alphanumeric() || b"+#{}<>/".contains(&c)) {
                return Self::default();
            }
            *slot = c.to_ascii_uppercase();
        }
        Self(out)
    }

    /// The letters; empty for an icon with none.
    #[must_use]
    pub fn as_str(&self) -> &str {
        let len = self.0.iter().position(|&c| c == 0).unwrap_or(self.0.len());
        std::str::from_utf8(&self.0[..len]).unwrap_or_default()
    }
}

impl std::fmt::Debug for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.as_str())
    }
}

/// How a file's icon looks. Types with the same look share one drawn icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look {
    /// The picture.
    pub art: Art,
    /// The letters on the large form, for pictures that have any.
    pub label: Label,
    /// The letters on the small form (lists), which has room for three.
    pub short: Label,
    /// The format's own color, `0xRRGGBB`, for pictures that differ by it (0 for the others). The
    /// icon takes its hue; how light it is, the whole set has in common.
    pub color: u32,
    /// Professional formats (CAD, 3D) whose programs have icons people tell their files by:
    /// Windows' icon for the type goes first, this one shows where Windows has none.
    pub system_first: bool,
}

impl Look {
    /// A picture that says it all by itself.
    const fn plain(art: Art) -> Self {
        Self {
            art,
            label: Label([0; 4]),
            short: Label([0; 4]),
            color: 0,
            system_first: false,
        }
    }

    const fn colored(art: Art, color: u32) -> Self {
        Self {
            color,
            ..Self::plain(art)
        }
    }

    fn lettered(art: Art, label: &str, color: u32) -> Self {
        let label = Label::new(label);
        let text = label.as_str();
        Self {
            label,
            short: Label::new(&text[..text.len().min(3)]),
            ..Self::colored(art, color)
        }
    }

    fn short(mut self, short: &str) -> Self {
        self.short = Label::new(short);
        self
    }

    const fn system_first(mut self) -> Self {
        self.system_first = true;
        self
    }

    /// The look of a file of `kind` with the lowercase extension `ext` (empty: none, or not
    /// known). `kind` is what the file was found to be, which the extension alone may not say (a
    /// `.ts` recording, a file without an extension).
    #[must_use]
    pub fn of(kind: FileKind, ext: &str) -> Self {
        if kind == FileKind::Video && ext == "ts" {
            return Self::plain(Art::Video);
        }
        if let Some(look) = Self::of_extension(ext) {
            return look;
        }
        Self::plain(match kind {
            FileKind::Image => Art::Photo,
            FileKind::Video => Art::Video,
            FileKind::Audio => Art::Audio,
            FileKind::Archive => return Self::colored(Art::Archive, TAR),
            FileKind::Code if ext.is_empty() => return Self::lettered(Art::Code, "<>", CODE),
            FileKind::Code => return Self::lettered(Art::Code, ext, CODE),
            FileKind::Text => Art::Text,
            FileKind::Pdf => Art::Pdf,
            FileKind::Document => Art::Doc,
            FileKind::Spreadsheet => Art::Sheet,
            FileKind::Presentation => Art::Slides,
            FileKind::Executable => Art::App,
            FileKind::Shortcut => Art::Link,
            FileKind::Font => Art::Font,
            FileKind::DiskImage => Art::Disk,
            FileKind::Folder | FileKind::Other if Label::new(ext) == Label::default() => Art::Blank,
            FileKind::Folder | FileKind::Other => return Self::lettered(Art::Unknown, ext, 0),
        })
    }

    /// The look of the lowercase extension `ext`, where the set has one for it.
    #[must_use]
    pub fn of_extension(ext: &str) -> Option<Self> {
        let code = |label, color| Self::lettered(Art::Code, label, color);
        let script = |color| Self::lettered(Art::Script, ext, color);
        let data = |color| Self::lettered(Art::Data, ext, color);
        let archive = |color| Self::colored(Art::Archive, color);
        Some(match ext {
            // Documents
            "doc" | "docx" | "docm" | "dot" | "dotx" | "odt" | "pages" => Self::plain(Art::Doc),
            "xls" | "xlsx" | "xlsm" | "xlsb" | "xlt" | "xltx" | "ods" | "numbers" => {
                Self::plain(Art::Sheet)
            }
            "ppt" | "pptx" | "pptm" | "pps" | "ppsx" | "potx" | "odp" | "key" => {
                Self::plain(Art::Slides)
            }
            "pdf" => Self::plain(Art::Pdf),
            "txt" | "rtf" | "rst" | "nfo" => Self::plain(Art::Text),
            "log" => Self::plain(Art::Log),
            "md" | "markdown" => Self::plain(Art::Markdown),
            "csv" | "tsv" => Self::plain(Art::Csv),
            "epub" | "mobi" | "azw3" | "fb2" => Self::plain(Art::Ebook),
            // Pictures, films and sound: the shape tells them, and the name has the format
            "svg" | "ai" | "eps" => Self::plain(Art::Vector),
            "psd" | "xcf" => Self::plain(Art::Layers),
            ext if crate::raw::is_raw_extension(ext) => Self::plain(Art::Raw),
            "m2ts" | "rmvb" | "3gp" | "vob" => Self::plain(Art::Video),
            "srt" | "ass" | "ssa" | "vtt" | "lrc" => Self::plain(Art::Subtitle),
            "mid" | "midi" | "amr" => Self::plain(Art::Audio),
            "m3u" | "m3u8" | "pls" | "cue" => Self::plain(Art::Playlist),
            // Archives: the formats people tell apart have a color each
            "zip" | "001" | "z01" | "jar" => archive(0xd9_a441),
            "rar" => archive(0x7c_6bb0),
            "7z" => archive(0x5f_7a8a),
            "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "cab" | "lz4" => archive(TAR),
            "vmdk" | "vdi" | "wim" | "esd" | "qcow2" => Self::plain(Art::Disk),
            // Source code says its language
            "py" | "pyw" => code("PY", 0x2f_90b9),
            "ipynb" => code("NB", 0xd9_8e32),
            "js" | "mjs" | "cjs" => code("JS", 0xe3_b505),
            "ts" => code("TS", 0x2e_6fa8),
            "tsx" => code("TSX", 0x3e_9bb5),
            "jsx" => code("JSX", 0x3e_9bb5),
            "rs" => code("RS", 0xc0_4a3e),
            "go" => code("GO", 0x4f_ae97),
            "c" => code("C", CODE),
            "h" | "hpp" => code("H", 0x7a_6fb0),
            "cpp" | "cc" | "cxx" => code("C++", 0x33_598f),
            "cs" => code("C#", 0x7a_4fa3),
            "java" => code("JAVA", 0xd6_455a),
            "kt" => code("KT", 0x86_61c9),
            "php" => code("PHP", 0x66_70ac),
            "rb" => code("RB", 0xb0_3050),
            "swift" => code("SWFT", 0xe8_734a).short("SW"),
            "dart" => code("DART", 0x3e_9bb5).short("DRT"),
            "lua" => code("LUA", 0x3b_4a9e),
            "r" => code("R", 0x2f_7fb8),
            "vue" => code("VUE", 0x5d_be8a),
            "svelte" => code("SVLT", 0xd9_5f43).short("SV"),
            "html" | "htm" => code("HTML", 0xe8_734a).short("<>"),
            "css" => code("CSS", 0x6a_4fb8),
            "scss" | "less" => code(ext, 0xd6_6a92),
            "sql" => code("SQL", 0x2c_7a8f),
            // Data and settings
            "json" | "jsonc" => Self::lettered(Art::Data, "JSON", 0x7a_7a72).short("{}"),
            "xml" => data(0x8a_3f7a),
            "yaml" | "yml" => Self::lettered(Art::Data, "YAML", 0xc0_506a).short("YML"),
            "toml" => data(0xa6_6a3c).short("TML"),
            "ini" | "cfg" | "conf" | "lock" | "env" | "inf" => Self::plain(Art::Config),
            "reg" => Self::plain(Art::Registry),
            // Scripts
            "bat" | "cmd" => script(0x5d_6b80),
            "ps1" | "psm1" => script(0x2e_6fa8).short("PS"),
            "sh" | "bash" | "zsh" => script(0x4a_9e5f),
            // Programs
            "msi" | "msix" | "appx" => Self::plain(Art::Installer),
            "dll" | "sys" | "ocx" => Self::plain(Art::Library),
            "apk" => Self::plain(Art::Android),
            // The rest
            "db" | "sqlite" | "mdb" | "accdb" => Self::plain(Art::Database),
            "eml" | "msg" => Self::plain(Art::Mail),
            "ics" => Self::plain(Art::Calendar),
            "vcf" => Self::plain(Art::Contact),
            "torrent" => Self::plain(Art::Torrent),
            "pem" | "cer" | "crt" | "pfx" | "p12" => Self::plain(Art::Key),
            "tmp" | "part" | "crdownload" => Self::plain(Art::Partial),
            "stl" | "obj" | "fbx" | "3mf" | "glb" | "blend" => {
                Self::plain(Art::Model).system_first()
            }
            "dwg" | "dxf" | "step" | "stp" => Self::plain(Art::Cad).system_first(),
            _ => return None,
        })
    }
}

const TAR: u32 = 0x5d_be8a; // koushao green
const CODE: u32 = 0x3a_5a8c; // dailan

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filetype::kind_for_extension;

    fn look(ext: &str) -> Look {
        Look::of(kind_for_extension(ext), ext)
    }

    /// Formats of one kind that people tell apart don't look the same (#205, #908, #1310).
    #[test]
    fn formats_of_one_kind_look_different() {
        for pair in [
            ("zip", "rar"),
            ("rar", "7z"),
            ("py", "ts"),
            ("js", "html"),
            ("md", "txt"),
            ("csv", "txt"),
            ("bat", "ps1"),
            ("mp4", "srt"),
            ("mp3", "m3u"),
            ("jpg", "svg"),
            ("exe", "msi"),
        ] {
            assert_ne!(look(pair.0), look(pair.1), "{pair:?}");
        }
        // Those that don't differ share one icon.
        for pair in [("js", "mjs"), ("yaml", "yml"), ("doc", "docx")] {
            assert_eq!(look(pair.0), look(pair.1), "{pair:?}");
        }
    }

    /// What a file turned out to be goes before its extension.
    #[test]
    fn the_kind_found_by_content_counts() {
        let recording = Look::of(FileKind::Video, "ts");
        assert_eq!(recording.art, Art::Video);
        assert_eq!(look("ts").art, Art::Code);
        // A script without an extension.
        assert_eq!(Look::of(FileKind::Code, "").short.as_str(), "<>");
        assert_eq!(Look::of(FileKind::Other, "").art, Art::Blank);
    }

    /// An unknown type shows its extension, as far as the icons have letters for it.
    #[test]
    fn unknown_types_show_their_extension() {
        let dat = look("dat");
        assert_eq!((dat.art, dat.label.as_str()), (Art::Unknown, "DAT"));
        let long = look("sketchbook");
        assert_eq!((long.label.as_str(), long.short.as_str()), ("SKET", "SKE"));
        assert_eq!(look("檔案").art, Art::Blank);
        assert_eq!(look("a b").art, Art::Blank);
    }

    /// Every look's small form has room for its letters.
    #[test]
    fn short_labels_fit_the_small_form() {
        for ext in [
            "java", "html", "swift", "json", "yaml", "toml", "svelte", "dart", "sketch",
        ] {
            assert!(look(ext).short.as_str().len() <= 3, "{ext}");
        }
    }
}
