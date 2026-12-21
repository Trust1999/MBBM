use crate::models::common::datum_record::DatumRecord;
use crate::models::common::email_record::EmailRecord;
use crate::models::common::geschlecht_record::GeschlechtRecord;
use crate::models::common::nachname_record::NachnameRecord;
use crate::models::common::vorname_record::VornameRecord;
use crate::models::user::username_record::UserNameRecord;

pub struct UserIdRecord {
    user_id: uuid::Uuid,
}

pub struct User {
    user_id: UserIdRecord,
    username: UserNameRecord,
    vorname: VornameRecord,
    nachname: NachnameRecord,
    geschlecht: GeschlechtRecord,
    geburtstag: DatumRecord,
    email: EmailRecord,
}
