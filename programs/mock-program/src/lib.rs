use anchor_lang::prelude::*;

declare_id!("7nzDTpgCNrTdNxs18FJKoELaWXSotoD6Dcd6BMSuJMtS");

#[derive(Clone, Copy, PartialEq, Eq, AnchorDeserialize, AnchorSerialize)]
pub enum MockEnum {
    VariantOne,
    VariantTwo,
    VariantThree,
}

impl MockEnum {
    pub const VARIANT_ONE: &[u8] = b"variant_one";
    pub const VARIANT_TWO: &[u8] = b"variant_two";
    pub const VARIANT_THREE: &[u8] = b"variant_three";

    pub const fn seed(&self) -> &'static [u8] {
        match self {
            MockEnum::VariantOne => Self::VARIANT_ONE,
            MockEnum::VariantTwo => Self::VARIANT_TWO,
            MockEnum::VariantThree => Self::VARIANT_THREE,
        }
    }
}

#[account]
pub struct MockStruct {
    pub field_one: [u8; 20],
    pub field_two: MockEnum,
    pub field_three: u64,
}

#[program]
pub mod mock_program {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        enum_member: MockEnum,
        some_bytes: [u8; 20],
        dummy_u64: u64,
    ) -> Result<()> {
        ctx.accounts.init(enum_member, some_bytes)
    }
}
#[derive(Accounts)]
#[instruction(enum_member: MockEnum, some_bytes: [u8; 20])]
pub struct Initialize<'info> {
    #[account(init, payer = user, space = 8 + 20 + 1, seeds = [enum_member.seed(), some_bytes.as_ref()], bump)]
    pub mock_account: Account<'info, MockStruct>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    pub fn init(&mut self, enum_member: MockEnum, some_bytes: [u8; 20]) -> Result<()> {
        self.mock_account.set_inner(MockStruct {
            field_one: some_bytes,
            field_two: enum_member,
            field_three: 42,
        });

        Ok(())
    }
}