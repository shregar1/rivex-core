use super::{Match, Params};
use matchit::Router as MatchitRouter;
use std::collections::HashMap;
use std::fmt;

pub struct Router<T> {
    trees: HashMap<String, MatchitRouter<usize>>,
    handlers: Vec<T>,
    paths: Vec<String>,
}

impl<T> Router<T> {
    pub fn new() -> Self {
        Self {
            trees: HashMap::new(),
            handlers: Vec::new(),
            paths: Vec::new(),
        }
    }

    pub fn insert(&mut self, method: &str, path: &str, handler: T) -> Result<(), InsertError> {
        let idx = self.handlers.len();

        let tree = self.trees.entry(method.to_uppercase()).or_default();

        // Insert into the matchit tree FIRST — if it fails, we don't
        // push the handler/path, avoiding orphaned entries.
        tree.insert(path, idx).map_err(|e| InsertError {
            message: e.to_string(),
        })?;

        self.handlers.push(handler);
        self.paths.push(path.to_string());

        Ok(())
    }

    pub fn resolve(&self, method: &str, path: &str) -> Option<Match<'_, T>> {
        let tree = self.trees.get(method)?;
        let matched = tree.at(path).ok()?;

        let handler = &self.handlers[*matched.value];
        let mut params = Params::new();
        for (k, v) in matched.params.iter() {
            params.insert(k.to_string(), v.to_string());
        }

        Some(Match { handler, params })
    }

    pub fn at(&self, idx: usize) -> Option<&T> {
        self.handlers.get(idx)
    }

    pub fn has_route(&self, path: &str) -> bool {
        self.trees.values().any(|tree| tree.at(path).is_ok())
    }

    pub fn route_count(&self) -> usize {
        self.handlers.len()
    }

    pub fn methods_for_path(&self, path: &str) -> Vec<String> {
        self.trees
            .iter()
            .filter(|(_, tree)| tree.at(path).is_ok())
            .map(|(method, _)| method.clone())
            .collect()
    }
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub struct InsertError {
    message: String,
}

impl fmt::Display for InsertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for InsertError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_router_empty() {
        let router: Router<String> = Router::new();
        assert_eq!(router.route_count(), 0);
    }

    #[test]
    fn test_insert_and_resolve() {
        let mut router = Router::new();
        router
            .insert("GET", "/hello", "handler".to_string())
            .unwrap();
        let matched = router.resolve("GET", "/hello").unwrap();
        assert_eq!(matched.handler, "handler");
    }

    #[test]
    fn test_resolve_with_params() {
        let mut router = Router::new();
        router.insert("GET", "/users/:id", 1).unwrap();
        let matched = router.resolve("GET", "/users/42").unwrap();
        assert_eq!(*matched.handler, 1);
        assert_eq!(matched.params.get("id"), Some("42"));
    }

    #[test]
    fn test_resolve_wrong_method() {
        let mut router = Router::new();
        router.insert("GET", "/hello", 1).unwrap();
        assert!(router.resolve("POST", "/hello").is_none());
    }

    #[test]
    fn test_resolve_wrong_path() {
        let mut router = Router::new();
        router.insert("GET", "/hello", 1).unwrap();
        assert!(router.resolve("GET", "/nonexistent").is_none());
    }

    #[test]
    fn test_has_route() {
        let mut router = Router::new();
        router.insert("GET", "/exists", 1).unwrap();
        assert!(router.has_route("/exists"));
    }

    #[test]
    fn test_has_route_false() {
        let router: Router<i32> = Router::new();
        assert!(!router.has_route("/nope"));
    }

    #[test]
    fn test_route_count() {
        let mut router = Router::new();
        router.insert("GET", "/a", 1).unwrap();
        router.insert("POST", "/b", 2).unwrap();
        router.insert("PUT", "/c", 3).unwrap();
        assert_eq!(router.route_count(), 3);
    }

    #[test]
    fn test_at_index() {
        let mut router = Router::new();
        router.insert("GET", "/first", "first".to_string()).unwrap();
        router
            .insert("GET", "/second", "second".to_string())
            .unwrap();
        assert_eq!(router.at(0), Some(&"first".to_string()));
        assert_eq!(router.at(1), Some(&"second".to_string()));
    }

    #[test]
    fn test_at_out_of_bounds() {
        let router: Router<i32> = Router::new();
        assert!(router.at(99).is_none());
    }

    #[test]
    fn test_methods_for_path() {
        let mut router = Router::new();
        router.insert("GET", "/items", 1).unwrap();
        router.insert("POST", "/items", 2).unwrap();
        let mut methods = router.methods_for_path("/items");
        methods.sort();
        assert_eq!(methods, vec!["GET", "POST"]);
    }

    #[test]
    fn test_methods_for_path_empty() {
        let router: Router<i32> = Router::new();
        let methods = router.methods_for_path("/nonexistent");
        assert!(methods.is_empty());
    }

    #[test]
    fn test_multiple_methods_same_path() {
        let mut router = Router::new();
        router
            .insert("GET", "/items", "get_handler".to_string())
            .unwrap();
        router
            .insert("POST", "/items", "post_handler".to_string())
            .unwrap();

        let get_match = router.resolve("GET", "/items").unwrap();
        assert_eq!(get_match.handler, "get_handler");

        let post_match = router.resolve("POST", "/items").unwrap();
        assert_eq!(post_match.handler, "post_handler");
    }

    #[test]
    fn test_default() {
        let router: Router<i32> = Router::default();
        assert_eq!(router.route_count(), 0);
        assert!(router.at(0).is_none());
    }

    #[test]
    fn test_insert_error_display() {
        let err = InsertError {
            message: "duplicate route".to_string(),
        };
        assert_eq!(format!("{}", err), "duplicate route");
    }
}
