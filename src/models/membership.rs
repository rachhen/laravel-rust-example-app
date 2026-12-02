use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

#[model]
pub struct Membership {
    pub id: i64,
    pub user_id: i64,
    pub organization_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

#[factory(Membership)]
pub struct MembershipFactory;

impl MembershipFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Membership> {
        create!(Membership {
            user: User::factory(),
            organization: Organization::factory(),
        })
    }
}
