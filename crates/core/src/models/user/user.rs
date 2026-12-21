use crate::models::common::datum::Datum;
use crate::models::common::nachname::Nachname;
use crate::models::common::vorname::Vorname;
use crate::models::user::username::UserName;

pub struct UserId{
    user_id: uuid::Uuid,
}

pub struct User{
    user_id: UserId,
    username: UserName,
    vorname: Vorname,
    nachname: Nachname,
    geburtstag: Datum,
}