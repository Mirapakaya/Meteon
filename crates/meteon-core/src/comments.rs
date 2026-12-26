use serde::{Deserialize, Serialize};

use crate::model::LocalComment;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CommentFilter {
    #[default]
    Open,
    Resolved,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentReply {
    pub id: String,
    pub author: String,
    pub body: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentThread {
    pub id: String,
    pub block_id: Option<String>,
    pub author: String,
    pub body: String,
    pub quote: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub resolved: bool,
    pub replies: Vec<CommentReply>,
}

impl CommentThread {
    pub fn from_local(c: &LocalComment) -> Self {
        Self {
            id: c.id.clone(),
            block_id: None,
            author: c.author.clone(),
            body: c.body.clone(),
            quote: c.quote.clone(),
            created_at: c.created_at,
            updated_at: c.created_at,
            resolved: c.resolved,
            replies: Vec::new(),
        }
    }

    pub fn add_reply(&mut self, id: String, author: String, body: String, now: i64) {
        self.replies.push(CommentReply {
            id,
            author,
            body,
            created_at: now,
        });
        self.updated_at = now;
    }

    pub fn edit_body(&mut self, body: String, now: i64) {
        self.body = body;
        self.updated_at = now;
    }

    pub fn set_resolved(&mut self, resolved: bool, now: i64) {
        self.resolved = resolved;
        self.updated_at = now;
    }
}

pub fn filter_comments(threads: &[CommentThread], filter: CommentFilter) -> Vec<&CommentThread> {
    threads
        .iter()
        .filter(|t| match filter {
            CommentFilter::Open => !t.resolved,
            CommentFilter::Resolved => t.resolved,
            CommentFilter::All => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_reply_edit_and_resolve_work() {
        let mut t = CommentThread {
            id: "c1".into(),
            block_id: Some("b1".into()),
            author: "Me".into(),
            body: "Initial note".into(),
            quote: Some("local".into()),
            created_at: 10,
            updated_at: 10,
            resolved: false,
            replies: Vec::new(),
        };
        t.add_reply("r1".into(), "Me".into(), "Follow-up".into(), 20);
        t.edit_body("Updated note".into(), 30);
        assert_eq!(t.replies.len(), 1);
        assert_eq!(t.body, "Updated note");
        assert_eq!(
            filter_comments(std::slice::from_ref(&t), CommentFilter::Open).len(),
            1
        );
        t.set_resolved(true, 40);
        assert_eq!(filter_comments(&[t], CommentFilter::Resolved).len(), 1);
    }
}
