struct FolgenIdRecord {
    kapitel: uuid::Uuid,
}

pub struct FolgeRecord {
    id: FolgenIdRecord,
    folgen_nummer: Option<usize>,
    name: Option<String>,
    laufzeit: Option<usize>,
}
