use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkItemId(u64);

impl WorkItemId {
    pub fn new(value: u64) -> Result<Self, DomainError> {
        if value == 0 {
            return Err(DomainError::InvalidId);
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkItem {
    id: WorkItemId,
    title: String,
    completed: bool,
}

impl WorkItem {
    pub fn new(id: WorkItemId, title: String) -> Result<Self, DomainError> {
        let title = title.trim().to_owned();
        if title.is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        if title.chars().count() > 120 {
            return Err(DomainError::TitleTooLong);
        }
        Ok(Self { id, title, completed: false })
    }

    pub const fn id(&self) -> WorkItemId { self.id }
    pub fn title(&self) -> &str { &self.title }
    pub const fn completed(&self) -> bool { self.completed }

    pub fn edit(&mut self, title: String, completed: bool) -> Result<(), DomainError> {
        let title = title.trim().to_owned();
        if title.is_empty() { return Err(DomainError::EmptyTitle); }
        if title.chars().count() > 120 { return Err(DomainError::TitleTooLong); }
        self.title = title;
        self.completed = completed;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidId,
    EmptyTitle,
    TitleTooLong,
    DuplicateId(WorkItemId),
    NotFound(WorkItemId),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId => write!(f, "identifier must be greater than zero"),
            Self::EmptyTitle => write!(f, "title must not be empty"),
            Self::TitleTooLong => write!(f, "title must contain at most 120 characters"),
            Self::DuplicateId(id) => write!(f, "work item {} already exists", id.get()),
            Self::NotFound(id) => write!(f, "work item {} was not found", id.get()),
        }
    }
}

impl std::error::Error for DomainError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder { IdAscending, IdDescending, TitleAscending }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetListQuery {
    pub title_contains: Option<String>,
    pub completed: Option<bool>,
    pub sort: SortOrder,
    pub offset: usize,
    pub limit: usize,
}

impl GetListQuery {
    pub fn validate(&self) -> Result<(), ListQueryError> {
        if self.limit == 0 || self.limit > 100 {
            return Err(ListQueryError::InvalidLimit);
        }
        if self.title_contains.as_ref().is_some_and(|s| s.trim().is_empty()) {
            return Err(ListQueryError::EmptyTitleFilter);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListQueryError { InvalidLimit, EmptyTitleFilter }

impl fmt::Display for ListQueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLimit => write!(f, "limit must be between 1 and 100"),
            Self::EmptyTitleFilter => write!(f, "title filter must not be blank"),
        }
    }
}
impl std::error::Error for ListQueryError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessCommand {
    Insert { item: WorkItem },
    Edit { id: WorkItemId, title: String, completed: bool },
    Delete { id: WorkItemId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessResult { Inserted(WorkItemId), Edited(WorkItemId), Deleted(WorkItemId) }

pub trait WorkItemRepository {
    fn get_record(&self, id: WorkItemId) -> Result<Option<WorkItem>, RepositoryError>;
    fn get_list(&self, query: &GetListQuery) -> Result<Vec<WorkItem>, RepositoryError>;
    fn insert(&mut self, item: WorkItem) -> Result<(), RepositoryError>;
    fn edit(&mut self, id: WorkItemId, title: String, completed: bool) -> Result<(), RepositoryError>;
    fn delete(&mut self, id: WorkItemId) -> Result<(), RepositoryError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError { Domain(DomainError), InvalidQuery(ListQueryError) }
impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(error) => write!(f, "{error}"),
            Self::InvalidQuery(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for RepositoryError {}
impl From<DomainError> for RepositoryError {
    fn from(value: DomainError) -> Self { Self::Domain(value) }
}
impl From<ListQueryError> for RepositoryError {
    fn from(value: ListQueryError) -> Self { Self::InvalidQuery(value) }
}

#[derive(Debug, Default)]
pub struct InMemoryWorkItemRepository { items: BTreeMap<WorkItemId, WorkItem> }

impl WorkItemRepository for InMemoryWorkItemRepository {
    fn get_record(&self, id: WorkItemId) -> Result<Option<WorkItem>, RepositoryError> {
        Ok(self.items.get(&id).cloned())
    }

    fn get_list(&self, query: &GetListQuery) -> Result<Vec<WorkItem>, RepositoryError> {
        query.validate()?;
        let filter = query.title_contains.as_deref().map(str::to_lowercase);
        let mut items: Vec<WorkItem> = self.items.values()
            .filter(|item| query.completed.is_none_or(|v| item.completed == v))
            .filter(|item| filter.as_ref().is_none_or(|needle| item.title.to_lowercase().contains(needle)))
            .cloned().collect();
        match query.sort {
            SortOrder::IdAscending => items.sort_by_key(WorkItem::id),
            SortOrder::IdDescending => items.sort_by_key(|item| std::cmp::Reverse(item.id())),
            SortOrder::TitleAscending => items.sort_by(|a, b| a.title.cmp(&b.title).then(a.id.cmp(&b.id))),
        }
        Ok(items.into_iter().skip(query.offset).take(query.limit).collect())
    }

    fn insert(&mut self, item: WorkItem) -> Result<(), RepositoryError> {
        let id = item.id();
        if self.items.contains_key(&id) { return Err(DomainError::DuplicateId(id).into()); }
        self.items.insert(id, item);
        Ok(())
    }

    fn edit(&mut self, id: WorkItemId, title: String, completed: bool) -> Result<(), RepositoryError> {
        let item = self.items.get_mut(&id).ok_or(DomainError::NotFound(id))?;
        item.edit(title, completed)?;
        Ok(())
    }

    fn delete(&mut self, id: WorkItemId) -> Result<(), RepositoryError> {
        self.items.remove(&id).map(|_| ()).ok_or(DomainError::NotFound(id).into())
    }
}

pub struct WorkItemService<R> { repository: R }
impl<R: WorkItemRepository> WorkItemService<R> {
    pub fn new(repository: R) -> Self { Self { repository } }
    pub fn get_record(&self, id: WorkItemId) -> Result<Option<WorkItem>, RepositoryError> {
        self.repository.get_record(id)
    }
    pub fn get_list(&self, query: &GetListQuery) -> Result<Vec<WorkItem>, RepositoryError> {
        self.repository.get_list(query)
    }
    pub fn process(&mut self, command: ProcessCommand) -> Result<ProcessResult, RepositoryError> {
        match command {
            ProcessCommand::Insert { item } => {
                let id = item.id();
                self.repository.insert(item)?;
                Ok(ProcessResult::Inserted(id))
            }
            ProcessCommand::Edit { id, title, completed } => {
                self.repository.edit(id, title, completed)?;
                Ok(ProcessResult::Edited(id))
            }
            ProcessCommand::Delete { id } => {
                self.repository.delete(id)?;
                Ok(ProcessResult::Deleted(id))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u64, title: &str) -> WorkItem {
        WorkItem::new(WorkItemId::new(id).expect("valid test id"), title.to_owned())
            .expect("valid test item")
    }

    fn query() -> GetListQuery {
        GetListQuery { title_contains: None, completed: None, sort: SortOrder::IdAscending, offset: 0, limit: 20 }
    }

    #[test]
    fn insert_get_edit_and_delete_are_explicit() {
        let repository = InMemoryWorkItemRepository::default();
        let mut service = WorkItemService::new(repository);
        let id = WorkItemId::new(7).unwrap();

        assert_eq!(service.process(ProcessCommand::Insert { item: item(7, "  plan release ") }).unwrap(), ProcessResult::Inserted(id));
        let saved = service.get_record(id).unwrap().unwrap();
        assert_eq!(saved.title(), "plan release");

        assert_eq!(service.process(ProcessCommand::Edit { id, title: "ship release".into(), completed: true }).unwrap(), ProcessResult::Edited(id));
        let edited = service.get_record(id).unwrap().unwrap();
        assert_eq!(edited.title(), "ship release");
        assert!(edited.completed());

        assert_eq!(service.process(ProcessCommand::Delete { id }).unwrap(), ProcessResult::Deleted(id));
        assert!(service.get_record(id).unwrap().is_none());
    }

    #[test]
    fn duplicate_insert_and_missing_edit_are_errors() {
        let mut repository = InMemoryWorkItemRepository::default();
        repository.insert(item(1, "one")).unwrap();
        assert!(matches!(repository.insert(item(1, "duplicate")), Err(RepositoryError::Domain(DomainError::DuplicateId(_)))));
        let missing = WorkItemId::new(99).unwrap();
        assert!(matches!(repository.edit(missing, "x".into(), false), Err(RepositoryError::Domain(DomainError::NotFound(_)))));
    }

    #[test]
    fn list_filter_sort_and_pagination_are_typed() {
        let mut repository = InMemoryWorkItemRepository::default();
        repository.insert(item(1, "Write docs")).unwrap();
        repository.insert(item(2, "Fix bug")).unwrap();
        repository.insert(item(3, "Write tests")).unwrap();
        let q = GetListQuery { title_contains: Some("write".into()), completed: None,
            sort: SortOrder::IdDescending, offset: 0, limit: 1 };
        let result = repository.get_list(&q).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id().get(), 3);
    }

    #[test]
    fn invalid_page_size_is_rejected() {
        let repository = InMemoryWorkItemRepository::default();
        let q = GetListQuery { limit: 1000, ..query() };
        assert!(matches!(repository.get_list(&q), Err(RepositoryError::InvalidQuery(ListQueryError::InvalidLimit))));
    }
}
