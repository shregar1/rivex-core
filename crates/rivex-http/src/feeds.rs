use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

fn now_iso() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = dur.as_secs();
    let micros = dur.subsec_nanos() / 1000;
    let days = secs / 86400;
    let time_secs = secs % 86400;
    let hours = time_secs / 3600;
    let minutes = (time_secs % 3600) / 60;
    let seconds = time_secs % 60;
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z", 1970u64 + days / 365, 1, 1, hours, minutes, seconds, micros)
}

fn parse_date_ymd(s: &str) -> Option<(i64, u32, u32)> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() == 3 {
        let y = parts[0].parse::<i64>().ok()?;
        let m = parts[1].parse::<u32>().ok()?;
        let d = parts[2].parse::<u32>().ok()?;
        if m >= 1 && m <= 12 && d >= 1 && d <= 31 {
            return Some((y, m, d));
        }
    }
    None
}

fn epoch_days(y: i64, m: u32, d: u32) -> i64 {
    let (y, m) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
    let era = if y >= 0 { y } else { y - 399 };
    let year_of_era = era % 400;
    let day_of_era = (year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + (1461 * (m as i64 + 1) / 4 + d as i64 - 62)) as i64;
    let era_epoch = (era / 400) * 146097;
    era_epoch + day_of_era - 719529i64
}

fn format_rss_date(date_str: &str) -> String {
    let cleaned = date_str.replace("Z", "+00:00");
    for sep in &["T", " "] {
        if let Some(pos) = cleaned.find(*sep) {
            let date_part = &cleaned[..pos];
            if let Some((y, m, d)) = parse_date_ymd(date_part) {
                let ds = epoch_days(y, m, d);
                let wd = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][((ds + 4) % 7) as usize];
                let mn = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][m as usize - 1];
                return format!("{}, {:02} {} {:04} 00:00:00 +0000", wd, d, mn, y);
            }
        }
    }
    date_str.to_string()
}

pub struct SitemapUrl {
    pub loc: String,
    pub lastmod: Option<String>,
    pub changefreq: Option<String>,
    pub priority: Option<String>,
    pub images: Vec<String>,
}

pub struct Sitemap {
    urls: Vec<SitemapUrl>,
}

impl Sitemap {
    pub fn new() -> Self { Self { urls: Vec::new() } }
    pub fn add_url(&mut self, url: SitemapUrl) { self.urls.push(url); }

    pub fn render(&self) -> String {
        let mut out = String::with_capacity(256 + self.urls.len() * 200);
        let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        let _ = writeln!(out, r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">"#);
        for url in &self.urls {
            let _ = writeln!(out, "  <url>");
            let _ = writeln!(out, "    <loc>{}</loc>", escape_xml(&url.loc));
            if let Some(ref lastmod) = url.lastmod { let _ = writeln!(out, "    <lastmod>{}</lastmod>", escape_xml(lastmod)); }
            if let Some(ref cf) = url.changefreq { let _ = writeln!(out, "    <changefreq>{}</changefreq>", escape_xml(cf)); }
            if let Some(ref prio) = url.priority { let _ = writeln!(out, "    <priority>{}</priority>", prio); }
            for img in &url.images { let _ = writeln!(out, "    <image:image><image:loc>{}</image:loc></image:image>", escape_xml(img)); }
            let _ = writeln!(out, "  </url>");
        }
        let _ = writeln!(out, "</urlset>");
        out
    }

    pub fn len(&self) -> usize { self.urls.len() }
}

pub struct SitemapIndexEntry {
    pub loc: String,
    pub lastmod: Option<String>,
}

pub struct SitemapIndex {
    sitemaps: Vec<SitemapIndexEntry>,
}

impl SitemapIndex {
    pub fn new() -> Self { Self { sitemaps: Vec::new() } }
    pub fn add_sitemap(&mut self, entry: SitemapIndexEntry) { self.sitemaps.push(entry); }

    pub fn render(&self) -> String {
        let mut out = String::with_capacity(256 + self.sitemaps.len() * 128);
        let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        let _ = writeln!(out, r#"<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#);
        for sm in &self.sitemaps {
            let _ = writeln!(out, "  <sitemap>");
            let _ = writeln!(out, "    <loc>{}</loc>", escape_xml(&sm.loc));
            if let Some(ref lastmod) = sm.lastmod { let _ = writeln!(out, "    <lastmod>{}</lastmod>", escape_xml(lastmod)); }
            let _ = writeln!(out, "  </sitemap>");
        }
        let _ = writeln!(out, "</sitemapindex>");
        out
    }
}

pub struct RssItem {
    pub title: String,
    pub link: String,
    pub description: String,
    pub pub_date: Option<String>,
    pub author: Option<String>,
    pub guid: Option<String>,
    pub category: Option<String>,
}

pub struct RssFeed {
    title: String,
    link: String,
    description: String,
    language: String,
    items: Vec<RssItem>,
}

impl RssFeed {
    pub fn new(title: &str, link: &str, description: &str, language: &str) -> Self {
        Self {
            title: title.to_string(),
            link: link.to_string(),
            description: description.to_string(),
            language: language.to_string(),
            items: Vec::new(),
        }
    }

    pub fn add_item(&mut self, item: RssItem) { self.items.push(item); }

    pub fn render(&self) -> String {
        let mut out = String::with_capacity(512 + self.items.len() * 320);
        let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        let _ = writeln!(out, r#"<rss version="2.0">"#);
        let _ = writeln!(out, "  <channel>");
        let _ = writeln!(out, "    <title>{}</title>", escape_xml(&self.title));
        let _ = writeln!(out, "    <link>{}</link>", escape_xml(&self.link));
        let _ = writeln!(out, "    <description>{}</description>", escape_xml(&self.description));
        let _ = writeln!(out, "    <language>{}</language>", escape_xml(&self.language));
        for item in &self.items {
            let _ = writeln!(out, "    <item>");
            let _ = writeln!(out, "      <title>{}</title>", escape_xml(&item.title));
            let _ = writeln!(out, "      <link>{}</link>", escape_xml(&item.link));
            let _ = writeln!(out, "      <description>{}</description>", escape_xml(&item.description));
            if let Some(ref pd) = item.pub_date { let _ = writeln!(out, "      <pubDate>{}</pubDate>", format_rss_date(pd)); }
            if let Some(ref a) = item.author { let _ = writeln!(out, "      <author>{}</author>", escape_xml(a)); }
            if let Some(ref g) = item.guid { let _ = writeln!(out, "      <guid>{}</guid>", escape_xml(g)); }
            if let Some(ref c) = item.category { let _ = writeln!(out, "      <category>{}</category>", escape_xml(c)); }
            let _ = writeln!(out, "    </item>");
        }
        let _ = writeln!(out, "  </channel>");
        let _ = writeln!(out, "</rss>");
        out
    }
}

pub struct AtomEntry {
    pub title: String,
    pub link: String,
    pub summary: String,
    pub id: String,
    pub updated: String,
    pub published: Option<String>,
    pub author_name: Option<String>,
    pub author_email: Option<String>,
    pub category: Option<String>,
}

pub struct AtomFeed {
    title: String,
    link: String,
    id: String,
    subtitle: String,
    updated: String,
    entries: Vec<AtomEntry>,
}

impl AtomFeed {
    pub fn new(title: &str, link: &str, feed_id: &str, subtitle: &str) -> Self {
        let now = now_iso();
        Self {
            title: title.to_string(),
            link: link.to_string(),
            id: if feed_id.is_empty() {
                let dur = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
                format!("urn:uuid:{:016x}{:016x}", dur.as_secs(), dur.subsec_nanos())
            } else { feed_id.to_string() },
            subtitle: subtitle.to_string(),
            updated: now,
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: AtomEntry) { self.entries.push(entry); }

    pub fn render(&self) -> String {
        let mut out = String::with_capacity(512 + self.entries.len() * 384);
        let _ = writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        let _ = writeln!(out, r#"<feed xmlns="http://www.w3.org/2005/Atom">"#);
        let _ = writeln!(out, "  <title>{}</title>", escape_xml(&self.title));
        let _ = writeln!(out, "  <link href=\"{}\"/>", escape_xml(&self.link));
        let _ = writeln!(out, "  <id>{}</id>", escape_xml(&self.id));
        let _ = writeln!(out, "  <updated>{}</updated>", self.updated);
        if !self.subtitle.is_empty() { let _ = writeln!(out, "  <subtitle>{}</subtitle>", escape_xml(&self.subtitle)); }
        for entry in &self.entries {
            let _ = writeln!(out, "  <entry>");
            let _ = writeln!(out, "    <title>{}</title>", escape_xml(&entry.title));
            let _ = writeln!(out, "    <link href=\"{}\"/>", escape_xml(&entry.link));
            let _ = writeln!(out, "    <id>{}</id>", escape_xml(&entry.id));
            let _ = writeln!(out, "    <updated>{}</updated>", entry.updated);
            if let Some(ref p) = entry.published { let _ = writeln!(out, "    <published>{}</published>", p); }
            if !entry.summary.is_empty() { let _ = writeln!(out, "    <summary>{}</summary>", escape_xml(&entry.summary)); }
            if entry.author_name.is_some() || entry.author_email.is_some() {
                let _ = writeln!(out, "    <author>");
                if let Some(ref n) = entry.author_name { let _ = writeln!(out, "      <name>{}</name>", escape_xml(n)); }
                if let Some(ref e) = entry.author_email { let _ = writeln!(out, "      <email>{}</email>", escape_xml(e)); }
                let _ = writeln!(out, "    </author>");
            }
            if let Some(ref c) = entry.category { let _ = writeln!(out, "    <category term=\"{}\"/>", escape_xml(c)); }
            let _ = writeln!(out, "  </entry>");
        }
        let _ = writeln!(out, "</feed>");
        out
    }
}
