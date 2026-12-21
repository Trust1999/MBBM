struct FolgenId {
    kapitel: uuid::Uuid,
}

pub struct Folge {
    id: FolgenId,
    folgen_nummer: Option<usize>,
    name: Option<String>,
    laufzeit: Option<usize>,
}
