
use rand_core::{CryptoRng, RngCore};

use crate::{scalar_mul::VartimeMultiscalarMul, Ciphersuite, Element, *};

#[derive(Clone, Debug)]
pub struct Item<C: Ciphersuite> {
    vk: VerifyingKey<C>,
    sig: Signature<C>,
    c: Challenge<C>,
}

impl<C> Item<C>
where
    C: Ciphersuite,
{
    
    pub fn new<M>(vk: VerifyingKey<C>, sig: Signature<C>, msg: M) -> Result<Self, Error<C>>
    where
        M: AsRef<[u8]>,
    { panic!("STUB: not implemented") }
}

impl<C> Item<C>
where
    C: Ciphersuite,
{
    
    pub fn verify_single(self) -> Result<(), Error<C>> { panic!("STUB: not implemented") }
}

pub struct Verifier<C: Ciphersuite> {
    
    signatures: Vec<Item<C>>,
}

impl<C> Verifier<C>
where
    C: Ciphersuite,
{
    
    pub fn new() -> Verifier<C> { panic!("STUB: not implemented") }

    pub fn queue<I: Into<Item<C>>>(&mut self, item: I) { panic!("STUB: not implemented") }

    pub fn verify<R: RngCore + CryptoRng>(self, mut rng: R) -> Result<(), Error<C>> { panic!("STUB: not implemented") }
}

impl<C> Default for Verifier<C>
where
    C: Ciphersuite,
{
    fn default() -> Self { panic!("STUB: not implemented") }
}
