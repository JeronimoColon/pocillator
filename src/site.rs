// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is served, and where: every response, made once and kept under the path it answers. This
//! code uses `file.rs`, `answer.rs` and `request.rs`.

use std::collections::HashMap;

use crate::answer::Answer;
use crate::answer::file_answer;
use crate::answer::last_lines;
use crate::answer::not_found_answer;
use crate::file::File;
use crate::request::requested_path;

/// The folder that every address starts with, kept in the program's own type. We read it where it
/// is, and never copy or show it, because the program may hide it or wipe it.
pub(crate) type BasePath = Box<dyn AsRef<str> + Send + Sync>;

/// What is served on one port. It never changes.
pub(crate) struct Site {
    /// What a request's `Host` header (the line that says which site it's for) must be:
    /// `127.0.0.1:<port>`.
    host: String,
    base_path: Option<BasePath>,
    /// The response with each file, looked up by the file's name.
    file_answers: HashMap<String, Answer>,
    not_found: Answer,
    /// How the start of every response (its status line and headers) ends. It's kept only once,
    /// however many files there are.
    last_lines: Vec<u8>,
}

impl Site {
    /// The site for `files` on `port`, under `base_path` if there is one, with `header_lines` in
    /// every response.
    pub(crate) fn new(
        port: u16,
        base_path: Option<BasePath>,
        files: Vec<File>,
        header_lines: &str,
    ) -> Self {
        let mut file_answers = HashMap::new();
        for file in files {
            let answer = file_answer(&file.content_type, file.bytes);
            file_answers.insert(file.name, answer);
        }
        Self {
            host: format!("127.0.0.1:{port}"),
            base_path,
            file_answers,
            not_found: not_found_answer(),
            last_lines: last_lines(header_lines),
        }
    }

    /// The response to the request that starts with `head`, as the parts to send one after
    /// another.
    pub(crate) fn answer_to(&self, head: &[u8]) -> [&[u8]; 3] {
        let answer = requested_path(head, &self.host)
            .and_then(|path| self.file_answer_at(&path))
            .unwrap_or(&self.not_found);
        [&answer.first_lines, &self.last_lines, &answer.body]
    }

    /// The response with the file at `path`, which must be exactly `/<base path>/<name>`, or
    /// `/<name>` if there's no base path.
    fn file_answer_at(&self, path: &str) -> Option<&Answer> {
        let mut name = path.strip_prefix('/')?;
        if let Some(base_path) = &self.base_path {
            let base_path: &str = (**base_path).as_ref();
            name = name.strip_prefix(base_path)?.strip_prefix('/')?;
        }
        self.file_answers.get(name)
    }
}
