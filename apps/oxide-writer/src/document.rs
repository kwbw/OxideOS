use std::{
    collections::BTreeMap,
    fs::File,
    io::{Cursor, Read, Write},
    ops::Range,
    path::Path,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
type Result<T> = std::result::Result<T, String>;
const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const MAIN: &str = "word/document.xml";
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_XML: usize = 4 * 1024 * 1024;
const TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn escape(s: &str) -> Result<String> {
    if s.chars().any(
        |c| matches!(c,'\u{0}'..='\u{8}'|'\u{b}'|'\u{c}'|'\u{e}'..='\u{1f}'|'\u{fffe}'|'\u{ffff}'),
    ) {
        return Err("El texto contiene caracteres de control.".into());
    }
    Ok(s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
}
fn parse(s: &str) -> Result<roxmltree::Document<'_>> {
    if s.len() > MAX_XML {
        return Err("XML demasiado grande".into());
    }
    roxmltree::Document::parse_with_options(
        s,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 160_000,
            ..Default::default()
        },
    )
    .map_err(err)
}
#[derive(Default)]
pub struct Document {
    parts: BTreeMap<String, Vec<u8>>,
    spans: Vec<Vec<Range<usize>>>,
    original: Vec<String>,
    pub paragraphs: Vec<String>,
    pub text: String,
}
impl Document {
    pub fn existing(&self) -> bool {
        !self.parts.is_empty()
    }
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).map_err(err)?;
        if file.metadata().map_err(err)?.len() > MAX_BYTES as u64 {
            return Err("El archivo supera 32 MiB".into());
        }
        let mut buf = Vec::new();
        file.take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut buf)
            .map_err(err)?;
        Self::read(&buf)
    }
    fn read(buf: &[u8]) -> Result<Self> {
        if buf.len() > MAX_BYTES {
            return Err("DOCX demasiado grande".into());
        }
        let mut zip = ZipArchive::new(Cursor::new(buf)).map_err(err)?;
        if zip.len() > 1024 {
            return Err("Demasiadas partes en el documento".into());
        }
        let mut remaining = MAX_BYTES;
        let mut doc = Self::default();
        for i in 0..zip.len() {
            let part = zip.by_index(i).map_err(err)?;
            if part.is_dir() {
                continue;
            }
            let name = part.name().to_owned();
            let lower = name.to_ascii_lowercase();
            if part.enclosed_name().is_none()
                || lower.contains("vbaproject")
                || lower.contains("activex/")
                || lower.contains("embeddings/")
                || lower.contains("_xmlsignatures/")
            {
                return Err("Contenido activo, firmado o no compatible".into());
            }
            if part.size() > remaining as u64 {
                return Err("DOCX expandido supera 32 MiB".into());
            }
            let mut data = Vec::new();
            part.take(remaining as u64 + 1)
                .read_to_end(&mut data)
                .map_err(err)?;
            remaining = remaining
                .checked_sub(data.len())
                .ok_or("El archivo supera los límites")?;
            if lower.ends_with(".rels") {
                let rels = parse(std::str::from_utf8(&data).map_err(err)?)?;
                if rels.descendants().any(|n| {
                    n.attribute("TargetMode")
                        .is_some_and(|m| m.eq_ignore_ascii_case("External"))
                }) {
                    return Err(
                        "Este editor básico no guarda documentos con enlaces externos".into(),
                    );
                }
            }
            if doc.parts.insert(name, data).is_some() {
                return Err("Parte duplicada".into());
            }
        }
        let types = doc
            .parts
            .get("[Content_Types].xml")
            .ok_or("Faltan tipos DOCX")?;
        let types = parse(std::str::from_utf8(types).map_err(err)?)?;
        if !doc.parts.contains_key("_rels/.rels")||!types.descendants().any(|n|n.attribute("PartName")==Some("/word/document.xml")&&n.attribute("ContentType")==Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml")){
 return Err("Se requiere un DOCX estándar sin macros".into())
 }
        let source =
            std::str::from_utf8(doc.parts.get(MAIN).ok_or("Falta document.xml")?).map_err(err)?;
        let xml = parse(source)?;
        if !xml.root_element().has_tag_name((WORD, "document")) {
            return Err("No es un documento Word compatible".into());
        }
        for p in xml.descendants().filter(|p| p.has_tag_name((WORD, "p"))) {
            if p.descendants().any(|n| {
                n.has_tag_name((WORD, "p")) && n != p
                    || n.has_tag_name((WORD, "fldChar"))
                    || n.has_tag_name((WORD, "instrText"))
            }) {
                return Err("Campos o cuadros de texto complejos no admitidos".into());
            }
            let mut text = String::new();
            let mut spans = Vec::new();
            for t in p.descendants().filter(|t| t.has_tag_name((WORD, "t"))) {
                if t.children().any(|n| !n.is_text()) {
                    return Err("Texto con marcado no compatible".into());
                }
                if t.text().is_some() {
                    text.push_str(t.text().unwrap_or(""));
                    spans.push(t.range())
                }
            }
            if !spans.is_empty() {
                doc.original.push(text.clone());
                doc.paragraphs.push(text);
                doc.spans.push(spans);
            }
        }
        drop(xml);
        drop(types);
        if doc.spans.is_empty() {
            return Err("Sin párrafos editables".into());
        }
        Ok(doc)
    }
    fn xml(&self) -> Result<String> {
        if !self.existing() {
            let mut body = format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{WORD}"><w:body>"#
            );
            for line in self.text.split('\n') {
                body.push_str(&format!(
                    r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                    escape(line.trim_end_matches('\r'))?
                ))
            }
            return Ok(body + "</w:body></w:document>");
        }
        let original = std::str::from_utf8(&self.parts[MAIN]).map_err(err)?;
        let mut output = String::new();
        let mut at = 0;
        for ((spans, text), previous) in self.spans.iter().zip(&self.paragraphs).zip(&self.original)
        {
            if previous == text {
                continue;
            }
            if text.is_empty() {
                return Err("Deja al menos un espacio en el párrafo editado".into());
            }
            for (i, r) in spans.iter().enumerate() {
                output.push_str(&original[at..r.start]);
                let value = if i == 0 { escape(text)? } else { String::new() };
                output.push_str(&format!(
                    r#"<w:t xmlns:w="{WORD}" xml:space="preserve">{value}</w:t>"#
                ));
                at = r.end;
            }
        }
        output.push_str(&original[at..]);
        Ok(output)
    }
    fn encode(&self) -> Result<Vec<u8>> {
        let xml = self.xml()?;
        parse(&xml)?;
        let mut z = ZipWriter::new(Cursor::new(Vec::new()));
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        if !self.existing() {
            for (name, data) in [("[Content_Types].xml", TYPES), ("_rels/.rels", RELS)] {
                z.start_file(name, opts).map_err(err)?;
                z.write_all(data.as_bytes()).map_err(err)?;
            }
        }
        for (name, data) in &self.parts {
            if name != MAIN {
                z.start_file(name.as_str(), opts).map_err(err)?;
                z.write_all(data).map_err(err)?;
            }
        }
        z.start_file(MAIN, opts).map_err(err)?;
        z.write_all(xml.as_bytes()).map_err(err)?;
        let data = z.finish().map_err(err)?.into_inner();
        let check = Self::read(&data)?;
        if self.existing() && check.paragraphs != self.paragraphs {
            return Err("La verificación del texto falló. Se canceló el guardado".into());
        }
        Ok(data)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(std::ffi::OsStr::new("docx")))
        {
            return Err("Usa la extensión .docx".into());
        }
        let bytes = self.encode()?;
        let mut file = File::create_new(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                "El archivo ya existe. Elige otro nombre.".into()
            } else {
                err(e)
            }
        })?;
        file.write_all(&bytes).map_err(err)?;
        file.sync_all().map_err(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basic_and_unicode_roundtrip() {
        for text in [
            "Proyecto Oxide",
            "Árbol & <azul>\n東京",
            "   párrafo con espacios   ",
        ] {
            let d = Document {
                text: text.into(),
                ..Default::default()
            };
            let mut loaded = Document::read(&d.encode().unwrap()).unwrap();
            assert_eq!(loaded.paragraphs, text.split('\n').collect::<Vec<_>>());
            loaded.paragraphs[0] = "Texto editado & verificado".into();
            let after = Document::read(&loaded.encode().unwrap()).unwrap();
            assert_eq!(after.paragraphs, loaded.paragraphs);
        }
    }
    #[test]
    fn table_parts_and_formatted_runs() {
        let mut d = Document {
            text: "base".into(),
            ..Default::default()
        };
        d.parts.insert("word/media/test.bin".into(), vec![42, 50]);
        let mut z = ZipWriter::new(Cursor::new(Vec::new()));
        let xml = format!(
            r#"<w:document xmlns:w="{WORD}"><w:body><w:tbl><w:tr><w:tc><w:p><w:r><w:rPr><w:b/></w:rPr><w:t>un</w:t></w:r><w:r><w:t>o</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p><w:r><w:t>A &amp; B</w:t></w:r></w:p></w:body></w:document>"#
        );
        for (name, body) in [
            (MAIN, xml.as_str()),
            ("_rels/.rels", RELS),
            ("[Content_Types].xml", TYPES),
            ("word/media/test.bin", "*2"),
        ] {
            z.start_file(name, SimpleFileOptions::default()).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        }
        let mut doc = Document::read(&z.finish().unwrap().into_inner()).unwrap();
        assert_eq!(doc.paragraphs, ["uno", "A & B"]);
        doc.paragraphs[0] = "dos".into();
        let copy = Document::read(&doc.encode().unwrap()).unwrap();
        assert_eq!(copy.paragraphs, ["dos", "A & B"]);
        assert_eq!(
            copy.parts["word/media/test.bin"],
            d.parts["word/media/test.bin"]
        );
        assert!(copy.xml().unwrap().contains("<w:b/>"));
    }
    #[test]
    fn save_as_only() {
        let file = std::env::temp_dir().join(format!("oxide-writer-{}.docx", std::process::id()));
        let d = Document {
            text: "Primero".into(),
            ..Default::default()
        };
        d.save(&file).unwrap();
        let mut doc = Document::open(&file).unwrap();
        doc.paragraphs[0] = "Otro".into();
        assert!(doc.save(&file).is_err());
        assert_eq!(Document::open(&file).unwrap().paragraphs, ["Primero"]);
        std::fs::remove_file(file).unwrap();
        assert!(Document::read(b"not a zip").is_err());
    }
}
