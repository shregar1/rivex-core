use pyo3::prelude::*;
use pyo3::Bound;
use rivex_http::feeds::*;

#[pyclass]
pub struct PySitemap {
    inner: Sitemap,
}

#[pymethods]
impl PySitemap {
    #[new]
    fn new() -> Self {
        Self { inner: Sitemap::new() }
    }

    #[pyo3(signature = (loc, lastmod=None, changefreq=None, priority=None, images=None))]
    fn add_url(&mut self, loc: &str, lastmod: Option<&str>, changefreq: Option<&str>, priority: Option<&str>, images: Option<Vec<String>>) {
        self.inner.add_url(SitemapUrl {
            loc: loc.to_string(),
            lastmod: lastmod.map(|s| s.to_string()),
            changefreq: changefreq.map(|s| s.to_string()),
            priority: priority.map(|s| s.to_string()),
            images: images.unwrap_or_default(),
        });
    }

    fn render(&self) -> String { self.inner.render() }
    fn __len__(&self) -> usize { self.inner.len() }
}

#[pyclass]
pub struct PySitemapIndex {
    inner: SitemapIndex,
}

#[pymethods]
impl PySitemapIndex {
    #[new]
    fn new() -> Self {
        Self { inner: SitemapIndex::new() }
    }

    #[pyo3(signature = (loc, lastmod=None))]
    fn add_sitemap(&mut self, loc: &str, lastmod: Option<&str>) {
        self.inner.add_sitemap(SitemapIndexEntry {
            loc: loc.to_string(),
            lastmod: lastmod.map(|s| s.to_string()),
        });
    }

    fn render(&self) -> String { self.inner.render() }
}

#[pyclass]
pub struct PyRssFeed {
    inner: RssFeed,
}

#[pymethods]
impl PyRssFeed {
    #[new]
    #[pyo3(signature = (title, link, description="", language="en-us"))]
    fn new(title: &str, link: &str, description: &str, language: &str) -> Self {
        Self { inner: RssFeed::new(title, link, description, language) }
    }

    #[pyo3(signature = (title, link, description, pub_date=None, author=None, guid=None, category=None))]
    fn add_item(&mut self, title: &str, link: &str, description: &str, pub_date: Option<&str>, author: Option<&str>, guid: Option<&str>, category: Option<&str>) {
        self.inner.add_item(RssItem {
            title: title.to_string(),
            link: link.to_string(),
            description: description.to_string(),
            pub_date: pub_date.map(|s| s.to_string()),
            author: author.map(|s| s.to_string()),
            guid: guid.map(|s| s.to_string()),
            category: category.map(|s| s.to_string()),
        });
    }

    fn render(&self) -> String { self.inner.render() }
}

#[pyclass]
pub struct PyAtomFeed {
    inner: AtomFeed,
}

#[pymethods]
impl PyAtomFeed {
    #[new]
    #[pyo3(signature = (title, link, feed_id="", subtitle=""))]
    fn new(title: &str, link: &str, feed_id: &str, subtitle: &str) -> Self {
        Self { inner: AtomFeed::new(title, link, feed_id, subtitle) }
    }

    #[pyo3(signature = (title, link, summary, updated, published=None, author_name=None, author_email=None, category=None))]
    fn add_entry(&mut self, title: &str, link: &str, summary: &str, updated: &str, published: Option<&str>, author_name: Option<&str>, author_email: Option<&str>, category: Option<&str>) {
        self.inner.add_entry(AtomEntry {
            title: title.to_string(),
            link: link.to_string(),
            summary: summary.to_string(),
            id: link.to_string(),
            updated: updated.to_string(),
            published: published.map(|s| s.to_string()),
            author_name: author_name.map(|s| s.to_string()),
            author_email: author_email.map(|s| s.to_string()),
            category: category.map(|s| s.to_string()),
        });
    }

    fn render(&self) -> String { self.inner.render() }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySitemap>()?;
    m.add_class::<PySitemapIndex>()?;
    m.add_class::<PyRssFeed>()?;
    m.add_class::<PyAtomFeed>()?;
    Ok(())
}
