pub mod handlers;
pub mod models;

pub use models::{GoLink, GoLinkRequest};

use chrono::Utc;
use dashmap::DashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub links: Arc<DashMap<String, GoLink>>,
    pub data_file: String,
}

impl AppState {
    pub fn new(data_file: String) -> Self {
        let state = AppState {
            links: Arc::new(DashMap::new()),
            data_file,
        };
        state.load_from_file();
        state
    }

    pub fn load_from_file(&self) {
        if Path::new(&self.data_file).exists() {
            if let Ok(data) = fs::read_to_string(&self.data_file) {
                if let Ok(links) = serde_json::from_str::<Vec<GoLink>>(&data) {
                    for link in links {
                        self.links.insert(link.short.clone(), link);
                    }
                    log::info!("Loaded {} links from file", self.links.len());
                }
            }
        }
    }

    pub fn save_to_file(&self) -> Result<(), Box<dyn std::error::Error>> {
        let links: Vec<GoLink> = self
            .links
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let data = serde_json::to_string_pretty(&links)?;
        fs::write(&self.data_file, data)?;
        Ok(())
    }

    pub fn create_link(&self, request: GoLinkRequest) -> GoLink {
        let golink = GoLink {
            short: request.short.clone(),
            url: request.url,
            created_at: Utc::now(),
            last_used: None,
            usage_count: 0,
            is_dynamic: request.is_dynamic,
        };
        
        self.links.insert(request.short, golink.clone());
        let _ = self.save_to_file();
        
        golink
    }

    pub fn get_link(&self, short: &str) -> Option<GoLink> {
        self.links.get(short).map(|entry| entry.value().clone())
    }

    pub fn use_link(&self, short: &str) -> Option<String> {
        if let Some(mut entry) = self.links.get_mut(short) {
            entry.last_used = Some(Utc::now());
            entry.usage_count += 1;
            let url = entry.url.clone();
            drop(entry);
            
            let _ = self.save_to_file();
            Some(url)
        } else {
            None
        }
    }
    
    pub fn use_dynamic_link(&self, path: &str) -> Option<String> {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.is_empty() {
            return None;
        }
        
        let short = parts[0];
        if let Some(mut entry) = self.links.get_mut(short) {
            if !entry.is_dynamic {
                return None;
            }
            
            entry.last_used = Some(Utc::now());
            entry.usage_count += 1;
            let url = entry.url.clone();
            drop(entry);
            
            let final_url = if parts.len() > 1 {
                let captured = parts[1..].join("/");
                
                // Check if URL contains {*} placeholder
                if url.contains("{*}") {
                    url.replace("{*}", &captured)
                } else {
                    // Backward compatibility: append to end
                    let mut url = url;
                    if !url.ends_with('/') {
                        url.push('/');
                    }
                    url.push_str(&captured);
                    url
                }
            } else {
                // No captured part, just return the URL
                // If it contains {*}, replace with empty string
                if url.contains("{*}") {
                    url.replace("{*}", "")
                } else {
                    url
                }
            };
            
            let _ = self.save_to_file();
            Some(final_url)
        } else {
            None
        }
    }

    pub fn update_link(&self, short: &str, request: GoLinkRequest) -> Option<GoLink> {
        if let Some(mut entry) = self.links.get_mut(short) {
            entry.url = request.url.clone();
            entry.is_dynamic = request.is_dynamic;
            let mut updated = entry.clone();
            drop(entry);
            
            if short != request.short {
                self.links.remove(short);
                updated.short = request.short.clone();
                self.links.insert(request.short, updated.clone());
            }
            
            let _ = self.save_to_file();
            Some(updated)
        } else {
            None
        }
    }

    pub fn delete_link(&self, short: &str) -> bool {
        if self.links.remove(short).is_some() {
            let _ = self.save_to_file();
            true
        } else {
            false
        }
    }

    pub fn list_links(&self) -> Vec<GoLink> {
        let mut links: Vec<GoLink> = self
            .links
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        
        links.sort_by(|a, b| b.usage_count.cmp(&a.usage_count));
        links
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    fn create_test_state() -> (AppState, NamedTempFile) {
        let temp_file = NamedTempFile::new().unwrap();
        let state = AppState::new(temp_file.path().to_string_lossy().to_string());
        (state, temp_file)
    }

    #[test]
    fn test_create_link() {
        let (state, _temp) = create_test_state();
        
        let request = GoLinkRequest {
            short: "test".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        };
        
        let link = state.create_link(request);
        
        assert_eq!(link.short, "test");
        assert_eq!(link.url, "https://example.com");
        assert_eq!(link.usage_count, 0);
        assert!(link.last_used.is_none());
    }

    #[test]
    fn test_get_link() {
        let (state, _temp) = create_test_state();
        
        let request = GoLinkRequest {
            short: "test".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        };
        
        state.create_link(request);
        
        let link = state.get_link("test");
        assert!(link.is_some());
        assert_eq!(link.unwrap().url, "https://example.com");
        
        let missing = state.get_link("missing");
        assert!(missing.is_none());
    }

    #[test]
    fn test_use_link() {
        let (state, _temp) = create_test_state();
        
        let request = GoLinkRequest {
            short: "test".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        };
        
        state.create_link(request);
        
        let url = state.use_link("test");
        assert_eq!(url, Some("https://example.com".to_string()));
        
        let link = state.get_link("test").unwrap();
        assert_eq!(link.usage_count, 1);
        assert!(link.last_used.is_some());
    }

    #[test]
    fn test_update_link() {
        let (state, _temp) = create_test_state();
        
        let request = GoLinkRequest {
            short: "test".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        };
        
        state.create_link(request);
        
        let update_request = GoLinkRequest {
            short: "test".to_string(),
            url: "https://updated.com".to_string(),
            is_dynamic: false,
        };
        
        let updated = state.update_link("test", update_request);
        assert!(updated.is_some());
        assert_eq!(updated.unwrap().url, "https://updated.com");
    }

    #[test]
    fn test_update_link_with_rename() {
        let (state, _temp) = create_test_state();
        
        let request = GoLinkRequest {
            short: "old".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        };
        
        state.create_link(request);
        
        let update_request = GoLinkRequest {
            short: "new".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        };
        
        state.update_link("old", update_request);
        
        assert!(state.get_link("old").is_none());
        assert!(state.get_link("new").is_some());
    }

    #[test]
    fn test_delete_link() {
        let (state, _temp) = create_test_state();
        
        let request = GoLinkRequest {
            short: "test".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        };
        
        state.create_link(request);
        
        assert!(state.delete_link("test"));
        assert!(state.get_link("test").is_none());
        assert!(!state.delete_link("test")); // Already deleted
    }

    #[test]
    fn test_list_links_sorted_by_usage() {
        let (state, _temp) = create_test_state();
        
        state.create_link(GoLinkRequest {
            short: "a".to_string(),
            url: "https://a.com".to_string(),
            is_dynamic: false,
        });
        
        state.create_link(GoLinkRequest {
            short: "b".to_string(),
            url: "https://b.com".to_string(),
            is_dynamic: false,
        });
        
        state.create_link(GoLinkRequest {
            short: "c".to_string(),
            url: "https://c.com".to_string(),
            is_dynamic: false,
        });
        
        // Use links different number of times
        state.use_link("b");
        state.use_link("b");
        state.use_link("b");
        
        state.use_link("c");
        state.use_link("c");
        
        state.use_link("a");
        
        let links = state.list_links();
        
        assert_eq!(links[0].short, "b"); // 3 uses
        assert_eq!(links[1].short, "c"); // 2 uses
        assert_eq!(links[2].short, "a"); // 1 use
    }

    #[test]
    fn test_persistence() {
        let temp_file = NamedTempFile::new().unwrap();
        let file_path = temp_file.path().to_string_lossy().to_string();
        
        {
            let state = AppState::new(file_path.clone());
            
            state.create_link(GoLinkRequest {
                short: "test".to_string(),
                url: "https://example.com".to_string(),
                is_dynamic: false,
            });
            
            state.use_link("test");
        }
        
        // Create new state from same file
        let state2 = AppState::new(file_path);
        let links = state2.list_links();
        
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].short, "test");
        assert_eq!(links[0].usage_count, 1);
    }

    #[test]
    fn test_concurrent_access() {
        use std::sync::Arc;
        use std::thread;
        
        let (state, _temp) = create_test_state();
        let state = Arc::new(state);
        
        state.create_link(GoLinkRequest {
            short: "test".to_string(),
            url: "https://example.com".to_string(),
            is_dynamic: false,
        });
        
        let mut handles = vec![];
        
        for _ in 0..10 {
            let state_clone = Arc::clone(&state);
            let handle = thread::spawn(move || {
                state_clone.use_link("test");
            });
            handles.push(handle);
        }
        
        for handle in handles {
            handle.join().unwrap();
        }
        
        let link = state.get_link("test").unwrap();
        assert_eq!(link.usage_count, 10);
    }
    
    #[test]
    fn test_dynamic_links() {
        let (state, _temp) = create_test_state();
        
        // Test 1: Classic append-only dynamic link (backward compatibility)
        state.create_link(GoLinkRequest {
            short: "gh".to_string(),
            url: "https://github.com/myorg".to_string(),
            is_dynamic: true,
        });
        
        let url = state.use_dynamic_link("gh/universe");
        assert_eq!(url, Some("https://github.com/myorg/universe".to_string()));
        
        let url = state.use_dynamic_link("gh/repo/subfolder");
        assert_eq!(url, Some("https://github.com/myorg/repo/subfolder".to_string()));
        
        let url = state.use_dynamic_link("gh");
        assert_eq!(url, Some("https://github.com/myorg".to_string()));
        
        // Test 2: Pattern-based dynamic link with {*} placeholder
        state.create_link(GoLinkRequest {
            short: "issue".to_string(),
            url: "https://github.com/myorg/{*}/issues".to_string(),
            is_dynamic: true,
        });
        
        let url = state.use_dynamic_link("issue/universe");
        assert_eq!(url, Some("https://github.com/myorg/universe/issues".to_string()));
        
        let url = state.use_dynamic_link("issue/another-repo");
        assert_eq!(url, Some("https://github.com/myorg/another-repo/issues".to_string()));
        
        // Test with no captured part (should replace {*} with empty string)
        let url = state.use_dynamic_link("issue");
        assert_eq!(url, Some("https://github.com/myorg//issues".to_string()));
        
        // Test 3: Multiple {*} placeholders
        state.create_link(GoLinkRequest {
            short: "pr".to_string(),
            url: "https://github.com/{*}/pull/{*}".to_string(),
            is_dynamic: true,
        });
        
        let url = state.use_dynamic_link("pr/myorg/123");
        assert_eq!(url, Some("https://github.com/myorg/123/pull/myorg/123".to_string()));
        
        // Test 4: JIRA-style pattern
        state.create_link(GoLinkRequest {
            short: "jira".to_string(),
            url: "https://mycompany.atlassian.net/browse/PROJ-{*}".to_string(),
            is_dynamic: true,
        });
        
        let url = state.use_dynamic_link("jira/123");
        assert_eq!(url, Some("https://mycompany.atlassian.net/browse/PROJ-123".to_string()));
        
        // Test 5: Non-dynamic link
        state.create_link(GoLinkRequest {
            short: "static".to_string(),
            url: "https://static.com".to_string(),
            is_dynamic: false,
        });
        
        let url = state.use_dynamic_link("static/path");
        assert!(url.is_none());
        
        // Test non-existent dynamic link
        let url = state.use_dynamic_link("nonexistent/path");
        assert!(url.is_none());
        
        // Check usage counts
        let gh_link = state.get_link("gh").unwrap();
        assert_eq!(gh_link.usage_count, 3);
        
        let issue_link = state.get_link("issue").unwrap();
        assert_eq!(issue_link.usage_count, 3);
    }
}