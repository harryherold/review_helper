use std::convert::From;
use std::path::PathBuf;

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct RepositoryName(String);

impl RepositoryName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for RepositoryName {
    fn from(value: &str) -> Self {
        RepositoryName(value.to_string())
    }
}

impl From<&RepositoryName> for String {
    fn from(value: &RepositoryName) -> Self {
        value.0.clone()
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct ReviewName(String);

impl ReviewName {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for ReviewName {
    fn from(value: &str) -> Self {
        ReviewName(value.to_string())
    }
}

impl From<&ReviewName> for String {
    fn from(value: &ReviewName) -> Self {
        value.0.clone()
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct RepositoryStore {
    pub path: PathBuf,
    pub name: RepositoryName,
    pub first_commit: String,
    pub base_branch: String,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct DiffRangeStore {
    pub start: String,
    pub end: String,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct FileDiffStore {
    pub file_path: PathBuf,
    pub is_reviewed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NoteContextStore {
    General,
    Text(String),
    File {
        file: PathBuf,
        needs_reanchor: bool,
    },
    FileCodeLine {
        file: PathBuf,
        diff_range: DiffRangeStore,
        codeline: String,
        codeline_number: u32,
        needs_reanchor: bool,
    },
}

impl Default for NoteContextStore {
    fn default() -> Self {
        NoteContextStore::General
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct NoteStore {
    pub text: String,
    pub context: NoteContextStore,
    pub is_done: bool,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ReviewStore {
    pub diff_range: DiffRangeStore,
    pub file_diff_list: Vec<FileDiffStore>,
    pub notes: Vec<NoteStore>,
}

#[derive(thiserror::Error, Debug)]
pub enum StorageError {
    #[error("Repository '{0}' not found!")]
    RepositoryNotFound(String),
    #[error("Review '{0}' not found!")]
    ReviewNotFound(String),
    #[error("Io error occured: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialize error occured: {0}")]
    Serialize(String),
    #[error("Deserialize error occured: {0}")]
    Deserialize(String),
    #[error("Parse int error occured: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
    #[error("Parse bool error occured: {0}")]
    ParseBool(#[from] std::str::ParseBoolError),
}

pub type StorageResult<T> = Result<T, StorageError>;

pub trait ReviewHelperStorage {
    fn load_repositories(&self) -> StorageResult<Vec<RepositoryStore>>;
    fn save_repository(&self, repository_store: &RepositoryStore) -> StorageResult<()>;
    fn delete_repository(&self, repository_name: &RepositoryName) -> StorageResult<()>;
    fn load_review_names(&self, repository_name: &RepositoryName) -> StorageResult<Vec<ReviewName>>;
    fn load_review(&self, repository_name: &RepositoryName, review_name: &ReviewName) -> StorageResult<Option<ReviewStore>>;
    fn delete_review(&self, repository_name: &RepositoryName, review_name: &ReviewName) -> StorageResult<()>;
    fn rename_review(&self, repository_name: &RepositoryName, old_review_name: &ReviewName, new_review_name: &ReviewName) -> StorageResult<()>;
    fn save_review_notes(&self, repository_name: &RepositoryName, review_name: &ReviewName, notes: &[&NoteStore]) -> StorageResult<()>;
    fn save_review_file_diffs(
        &self,
        repository_name: &RepositoryName,
        review_name: &ReviewName,
        diff_range: &DiffRangeStore,
        file_diffs: &[&FileDiffStore],
    ) -> StorageResult<()>;
}
