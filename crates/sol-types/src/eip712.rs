use crate::SolValue;
use alloc::{borrow::Cow, string::String, vec::Vec};
use alloy_primitives::{Address, B256, FixedBytes, U256, keccak256};

// keccak256(encode_type()) indexed by field presence in declaration order.
const TYPE_HASHES: [B256; 32] = [
    alloy_primitives::b256!("20bcc3f8105eea47d067386e42e60246e89393cd61c512edd1e87688890fb914"),
    alloy_primitives::b256!("b2178a58fb1eefb359ecfdd57bb19c0bdd0f4e6eed8547f46600e500ed111af3"),
    alloy_primitives::b256!("bc027d3dfda1ddd4b660dee53f985a2f3b5ea30d0c0708b67f569aa0e361f302"),
    alloy_primitives::b256!("b03948446334eb9b2196d5eb166f69b9d49403eb4a12f36de8d3f9f3cb8e15c3"),
    alloy_primitives::b256!("c49a8e302e3e5d6753b2bb3dbc3c28deba5e16e2572a92aef568063c963e3465"),
    alloy_primitives::b256!("cc85e4a69ca54da41cc4383bb845cbd1e15ef8a13557a6bed09b8bea2a0d92ff"),
    alloy_primitives::b256!("95166bc3984a70c39067c848833f87eaf6f7ff10e67fbe819f683dfcefb080e2"),
    alloy_primitives::b256!("c2f8787176b8ac6bf7215b4adcc1e069bf4ab82d9ab1df05a57a91d425935b6e"),
    alloy_primitives::b256!("035aff83d86937d35b32e04f0ddc6ff469290eef2f1b692d8a815c89404d4749"),
    alloy_primitives::b256!("ee552a4f357a6d8ecee15fed74927d873616e6da31fd672327acf0916acc174a"),
    alloy_primitives::b256!("e7cfb1b0c6cc1826928f8134ec4aaff653c53c61279b10ee7b6a1c59f3c76dd2"),
    alloy_primitives::b256!("91ab3d17e3a50a9d89e63fd30b92be7f5336b03b287bb946787a83a9d62a2766"),
    alloy_primitives::b256!("47e79534a245952e8b16893a336b85a3d9ea9fa8c573f3d803afb92a79469218"),
    alloy_primitives::b256!("8cad95687ba82c2ce50e74f7b754645e5117c3a5bec8151c0726d5857980a866"),
    alloy_primitives::b256!("2aef22f9d7df5f9d21c56d14029233f3fdaa91917727e1eb68e504d27072d6cd"),
    alloy_primitives::b256!("8b73c3c69bb8fe3d512ecc4cf759cc79239f7b179b0ffacaa9a75d522b39400f"),
    alloy_primitives::b256!("ed46087c30783a9d27be533e9e6a1f834cec6daf2cfb016c9ab60d791039f983"),
    alloy_primitives::b256!("d1e3f5cf1a3ce7d7b6d652f790cb44165f3cdf0f3002d42f9f1d3e6a808e04b2"),
    alloy_primitives::b256!("9f81c44ff68aaf167190e696336e29da4c6f2ad153d3de14f4f266b70f7cb8d0"),
    alloy_primitives::b256!("599a80fcaa47b95e2323ab4d34d34e0cc9feda4b843edafcc30c7bdf60ea15bf"),
    alloy_primitives::b256!("564d3aac36678e91beb9d11156d0a35dcedd025eea11212d2b4c45436e4a71ba"),
    alloy_primitives::b256!("362651b35ace4088abd8ab4d0d426e15fe608272f8a9e51785f58e6621412710"),
    alloy_primitives::b256!("c514ad1a6ba6faad885aeab076fe6d1d4f0040791a4e8130fb9c163991fcf25d"),
    alloy_primitives::b256!("a604fff5a27d5951f334ccda7abff3286a8af29caeeb196a6f2b40a1dce7612b"),
    alloy_primitives::b256!("6268546d6d3d3a16ed8cfd22f4fe09a1d17f9af43838183ba533d41e284cf326"),
    alloy_primitives::b256!("e00d3e753977caaa77095a287e170b7e5fae131a2e1b3af70a3835665255081f"),
    alloy_primitives::b256!("082f63b4da7f252440ff2be2cdc878665c088a48be3d79095973b727c93fbaec"),
    alloy_primitives::b256!("36c25de3e541d5d970f66e4210d728721220fff5c077cc6cd008b3a0c62adab7"),
    alloy_primitives::b256!("71062c282d40422f744945d587dbf4ecfd4f9cfad1d35d62c944373009d96162"),
    alloy_primitives::b256!("ba3bbab4b37e6e20d315843d8bced25060386a557eeb60eefdbb4096f6ad6923"),
    alloy_primitives::b256!("b90aaffa4b0fc25d6056f438f2c06198968eaf6723d182f5f928441117424b8e"),
    alloy_primitives::b256!("d87cd6ef79d4e2b95e15ce8abf732db51ec771f1ca2edccf22a46c729ac56472"),
];

/// EIP-712 domain attributes used in determining the domain separator.
///
/// Unused fields are left out of the struct type.
///
/// Protocol designers only need to include the fields that make sense for
/// their signing domain.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "eip712-serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "eip712-serde", serde(rename_all = "camelCase"))]
pub struct Eip712Domain {
    /// The user readable name of signing domain, i.e. the name of the DApp or
    /// the protocol.
    #[cfg_attr(feature = "eip712-serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub name: Option<Cow<'static, str>>,

    /// The current major version of the signing domain. Signatures from
    /// different versions are not compatible.
    #[cfg_attr(feature = "eip712-serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub version: Option<Cow<'static, str>>,

    /// The EIP-155 chain ID. The user-agent should refuse signing if it does
    /// not match the currently active chain.
    #[cfg_attr(feature = "eip712-serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub chain_id: Option<U256>,

    /// The address of the contract that will verify the signature.
    #[cfg_attr(feature = "eip712-serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub verifying_contract: Option<Address>,

    /// A disambiguating salt for the protocol. This can be used as a domain
    /// separator of last resort.
    #[cfg_attr(feature = "eip712-serde", serde(default, skip_serializing_if = "Option::is_none"))]
    pub salt: Option<B256>,
}

impl Eip712Domain {
    /// The name of the struct.
    pub const NAME: &'static str = "EIP712Domain";

    /// Instantiate a new EIP-712 domain.
    ///
    /// Use the [`eip712_domain!`](crate::eip712_domain!) macro for easier
    /// instantiation.
    #[inline]
    pub const fn new(
        name: Option<Cow<'static, str>>,
        version: Option<Cow<'static, str>>,
        chain_id: Option<U256>,
        verifying_contract: Option<Address>,
        salt: Option<B256>,
    ) -> Self {
        Self { name, version, chain_id, verifying_contract, salt }
    }

    /// Calculate the domain separator for the domain object.
    #[inline]
    pub fn separator(&self) -> B256 {
        self.hash_struct()
    }

    /// The EIP-712-encoded type string.
    ///
    /// See [EIP-712 `encodeType`](https://eips.ethereum.org/EIPS/eip-712#definition-of-encodetype).
    pub fn encode_type(&self) -> String {
        // commas not included
        macro_rules! encode_type {
            ($($field:ident => $repr:literal),+ $(,)?) => {
                let mut ty = String::with_capacity(Self::NAME.len() + 2 $(+ $repr.len() * self.$field.is_some() as usize)+);
                ty.push_str(Self::NAME);
                ty.push('(');

                $(
                    if self.$field.is_some() {
                        ty.push_str($repr);
                    }
                )+
                if ty.ends_with(',') {
                    ty.pop();
                }

                ty.push(')');
                ty
            };
        }

        encode_type! {
            name               => "string name,",
            version            => "string version,",
            chain_id           => "uint256 chainId,",
            verifying_contract => "address verifyingContract,",
            salt               => "bytes32 salt",
        }
    }

    /// Calculates the [EIP-712 `typeHash`](https://eips.ethereum.org/EIPS/eip-712#rationale-for-typehash)
    /// for this domain.
    ///
    /// This is defined as the Keccak-256 hash of the
    /// [`encodeType`](Self::encode_type) string.
    #[inline]
    pub fn type_hash(&self) -> B256 {
        let mask = usize::from(self.name.is_some())
            | (usize::from(self.version.is_some()) << 1)
            | (usize::from(self.chain_id.is_some()) << 2)
            | (usize::from(self.verifying_contract.is_some()) << 3)
            | (usize::from(self.salt.is_some()) << 4);
        TYPE_HASHES[mask]
    }

    /// Returns the number of ABI words (32 bytes) that will be used to encode
    /// the domain.
    #[inline]
    pub const fn num_words(&self) -> usize {
        self.name.is_some() as usize
            + self.version.is_some() as usize
            + self.chain_id.is_some() as usize
            + self.verifying_contract.is_some() as usize
            + self.salt.is_some() as usize
    }

    /// Returns the number of bytes that will be used to encode the domain.
    #[inline]
    pub const fn abi_encoded_size(&self) -> usize {
        self.num_words() * 32
    }

    /// Encodes this domain using [EIP-712 `encodeData`](https://eips.ethereum.org/EIPS/eip-712#definition-of-encodedata)
    /// into the given buffer.
    pub fn encode_data_to(&self, out: &mut Vec<u8>) {
        out.reserve(self.abi_encoded_size());
        self.for_each_word(|word| out.extend_from_slice(word));
    }

    fn for_each_word(&self, mut append: impl FnMut(&[u8])) {
        // This only works because all of the fields are encoded as words.
        macro_rules! encode_opt {
            ($opt:expr) => {
                if let Some(t) = $opt {
                    append(t.tokenize().as_slice());
                }
            };
        }

        #[inline]
        #[allow(clippy::ptr_arg)]
        fn cow_keccak256(s: &Cow<'_, str>) -> FixedBytes<32> {
            keccak256(s.as_bytes())
        }

        encode_opt!(self.name.as_ref().map(cow_keccak256));
        encode_opt!(self.version.as_ref().map(cow_keccak256));
        encode_opt!(&self.chain_id);
        encode_opt!(&self.verifying_contract);
        encode_opt!(&self.salt);
    }

    /// Encodes this domain using [EIP-712 `encodeData`](https://eips.ethereum.org/EIPS/eip-712#definition-of-encodedata).
    pub fn encode_data(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_data_to(&mut out);
        out
    }

    /// Hashes this domain according to [EIP-712 `hashStruct`](https://eips.ethereum.org/EIPS/eip-712#definition-of-hashstruct).
    #[inline]
    pub fn hash_struct(&self) -> B256 {
        let mut buf = [0; 6 * 32];
        buf[..32].copy_from_slice(self.type_hash().as_slice());
        let mut len = 32;
        self.for_each_word(|word| {
            buf[len..len + 32].copy_from_slice(word);
            len += 32;
        });
        keccak256(&buf[..len])
    }
}

/// Convenience macro to instantiate an [EIP-712 domain](Eip712Domain).
///
/// This macro allows you to instantiate an [EIP-712 domain](Eip712Domain)
/// struct without manually writing `None` for unused fields.
///
/// It may be used to declare a domain with any combination of fields. Each
/// field must be labeled with the name of the field, and the fields must be in
/// order. The fields for the domain are:
/// - `name`
/// - `version`
/// - `chain_id`
/// - `verifying_contract`
/// - `salt`
///
/// # Examples
///
/// ```
/// # use alloy_sol_types::{Eip712Domain, eip712_domain};
/// # use alloy_primitives::keccak256;
/// const MY_DOMAIN: Eip712Domain = eip712_domain! {
///     name: "MyCoolProtocol",
/// };
///
/// let dynamic_name = String::from("MyCoolProtocol");
/// let my_other_domain: Eip712Domain = eip712_domain! {
///     name: dynamic_name,
///     version: "1.0.0",
///     salt: keccak256("my domain salt"),
/// };
/// ```
#[macro_export]
macro_rules! eip712_domain {
    (@opt) => { $crate::private::None };
    (@opt $e:expr) => { $crate::private::Some($e) };

    // special case literals to allow calling this in const contexts
    (@cow) => { $crate::private::None };
    (@cow $l:literal) => { $crate::private::Some($crate::private::Cow::Borrowed($l)) };
    (@cow $e:expr) => { $crate::private::Some(<$crate::private::Cow<'static, str> as $crate::private::From<_>>::from($e)) };

    (
        $(name: $name:expr,)?
        $(version: $version:expr,)?
        $(chain_id: $chain_id:expr,)?
        $(verifying_contract: $verifying_contract:expr,)?
        $(salt: $salt:expr)?
        $(,)?
    ) => {
        $crate::Eip712Domain::new(
            $crate::eip712_domain!(@cow $($name)?),
            $crate::eip712_domain!(@cow $($version)?),
            $crate::eip712_domain!(@opt $($crate::private::u256($chain_id))?),
            $crate::eip712_domain!(@opt $($verifying_contract)?),
            $crate::eip712_domain!(@opt $($salt)?),
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        version: "1",
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        version: "1",
        chain_id: 1,
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        version: "1",
        chain_id: 1,
        verifying_contract: Address::ZERO,
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        version: "1",
        chain_id: 1,
        verifying_contract: Address::ZERO,
        salt: B256::ZERO // no trailing comma
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        version: "1",
        chain_id: 1,
        verifying_contract: Address::ZERO,
        salt: B256::ZERO, // trailing comma
    };

    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        version: "1",
        // chain_id: 1,
        verifying_contract: Address::ZERO,
        salt: B256::ZERO,
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        // version: "1",
        chain_id: 1,
        verifying_contract: Address::ZERO,
        salt: B256::ZERO,
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        // version: "1",
        // chain_id: 1,
        verifying_contract: Address::ZERO,
        salt: B256::ZERO,
    };
    const _: Eip712Domain = eip712_domain! {
        name: "abcd",
        // version: "1",
        // chain_id: 1,
        // verifying_contract: Address::ZERO,
        salt: B256::ZERO,
    };
    const _: Eip712Domain = eip712_domain! {
        // name: "abcd",
        version: "1",
        // chain_id: 1,
        // verifying_contract: Address::ZERO,
        salt: B256::ZERO,
    };
    const _: Eip712Domain = eip712_domain! {
        // name: "abcd",
        version: "1",
        // chain_id: 1,
        verifying_contract: Address::ZERO,
        salt: B256::ZERO,
    };

    #[test]
    fn runtime_domains() {
        let _: Eip712Domain = eip712_domain! {
            name: String::new(),
            version: String::new(),
        };

        let my_string = String::from("!@#$%^&*()_+");
        let _: Eip712Domain = eip712_domain! {
            name: my_string.clone(),
            version: my_string,
        };

        let my_cow = Cow::from("my_cow");
        let _: Eip712Domain = eip712_domain! {
            name: my_cow.clone(),
            version: my_cow.into_owned(),
        };
    }

    #[test]
    fn all_domain_masks_type_hash_and_hash_struct() {
        let salt = FixedBytes::with_last_byte(0xab);
        let contract = Address::with_last_byte(0xcd);
        let chain_id = U256::from(42161u64);
        for mask in 0..32u8 {
            let domain = Eip712Domain {
                name: (mask & 1 != 0).then_some(Cow::Borrowed("AlloyTest")),
                version: (mask & 2 != 0).then_some(Cow::Borrowed("2.0")),
                chain_id: (mask & 4 != 0).then_some(chain_id),
                verifying_contract: (mask & 8 != 0).then_some(contract),
                salt: (mask & 16 != 0).then_some(salt),
            };
            let expected_type_hash = keccak256(domain.encode_type());
            assert_eq!(
                domain.type_hash(),
                expected_type_hash,
                "type_hash mismatch for mask {mask}"
            );

            let mut expected_preimage = Vec::with_capacity(192);
            expected_preimage.extend_from_slice(expected_type_hash.as_slice());
            expected_preimage.extend_from_slice(&domain.encode_data());
            assert_eq!(
                domain.hash_struct(),
                keccak256(&expected_preimage),
                "hash_struct mismatch for mask {mask}"
            );

            let mut prefixed = alloc::vec![0x19, 0x01];
            domain.encode_data_to(&mut prefixed);
            assert_eq!(&prefixed[..2], &[0x19, 0x01], "prefix corrupted for mask {mask}");
            assert_eq!(
                &prefixed[2..],
                domain.encode_data().as_slice(),
                "encode_data_to mismatch for mask {mask}"
            );
        }

        // Verify explicit word ordering for sparse mask (version + verifying_contract).
        let sparse = Eip712Domain {
            version: Some(Cow::Borrowed("v1")),
            verifying_contract: Some(contract),
            ..Default::default()
        };
        let encoded = sparse.encode_data();
        assert_eq!(encoded.len(), 64);
        assert_eq!(&encoded[..32], keccak256("v1").as_slice());
        assert_eq!(&encoded[32..], contract.into_word().as_slice());
    }
}
