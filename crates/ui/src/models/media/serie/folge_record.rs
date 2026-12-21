struct FolgenIdData {
    kapitel: uuid::Uuid,
}

pub struct FolgeData {
    id: Option<FolgenIdData>,
    folgen_nummer: Option<usize>,
    name: Option<String>,
    laufzeit: Option<usize>,
}
