use crate::{
    DynSolType, DynSolValue, Result,
    eip712::{PropertyDef, Resolver},
};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use alloy_primitives::{B256, keccak256};
use alloy_sol_types::{Eip712Domain, SolStruct};
use derive_more::{Deref, DerefMut, From, Into, IntoIterator};
use parser::TypeSpecifier;
use serde::{Deserialize, Serialize};

/// Custom types for `TypedData`.
#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deref, DerefMut, From, Into, IntoIterator,
)]
pub struct Eip712Types(#[into_iterator(owned, ref, ref_mut)] BTreeMap<String, Vec<PropertyDef>>);

impl<'de> Deserialize<'de> for Eip712Types {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let map: BTreeMap<String, Vec<PropertyDef>> = BTreeMap::deserialize(deserializer)?;

        for key in map.keys() {
            // ensure that all types are valid specifiers
            let _ = TypeSpecifier::parse_eip712(key).map_err(serde::de::Error::custom)?;
        }

        Ok(Self(map))
    }
}

/// Represents the [EIP-712](https://eips.ethereum.org/EIPS/eip-712) typed data
/// object.
///
/// Typed data is a JSON object containing type information, domain separator
/// parameters and the message object which has the following schema:
///
/// ```json
/// {
///     "type": "object",
///     "properties": {
///         "types": {
///             "type": "object",
///             "properties": {
///                 "EIP712Domain": { "type": "array" }
///             },
///             "additionalProperties": {
///                 "type": "array",
///                 "items": {
///                     "type": "object",
///                     "properties": {
///                         "name": { "type": "string" },
///                         "type": { "type": "string" }
///                     },
///                     "required": ["name", "type"]
///                 }
///             },
///             "required": ["EIP712Domain"]
///         },
///         "primaryType": { "type": "string" },
///         "domain": { "type": "object" },
///         "message": { "type": "object" }
///     },
///     "required": ["types", "primaryType", "domain", "message"]
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TypedData {
    /// Signing domain metadata. The signing domain is the intended context for
    /// the signature (e.g. the dapp, protocol, etc. that it's intended for).
    /// This data is used to construct the domain separator of the message.
    pub domain: Eip712Domain,

    /// The custom types used by this message.
    #[serde(rename = "types")]
    pub resolver: Resolver,

    /// The type of the message.
    #[serde(rename = "primaryType")]
    pub primary_type: String,

    /// The message to be signed.
    pub message: serde_json::Value,
}

/// `TypedData` is most likely going to be a stringified JSON object, so we have
/// to implement Deserialize manually to parse the string first.
///
/// See:
/// - Ethers.js: <https://github.com/ethers-io/ethers.js/blob/17969fe4169b44389dbd4da1dd85682eb3284d6f/src.ts/providers/provider-jsonrpc.ts#L415>
/// - Viem: <https://github.com/wagmi-dev/viem/blob/9aba19289832b22422e57265258fdf4beba83570/src/actions/wallet/signTypedData.ts#L178-L185>
impl<'de> Deserialize<'de> for TypedData {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct TypedDataHelper {
            #[serde(default)]
            domain: Eip712Domain,
            types: Resolver,
            #[serde(rename = "primaryType")]
            primary_type: String,
            #[serde(default)]
            message: serde_json::Value,
        }

        #[allow(unknown_lints, non_local_definitions)]
        impl From<TypedDataHelper> for TypedData {
            fn from(value: TypedDataHelper) -> Self {
                Self {
                    domain: value.domain,
                    resolver: value.types,
                    primary_type: value.primary_type,
                    message: value.message,
                }
            }
        }

        #[derive(Deserialize)]
        #[serde(untagged)]
        #[allow(clippy::large_enum_variant)]
        enum StrOrVal {
            Str(String),
            Val(TypedDataHelper),
        }

        match StrOrVal::deserialize(deserializer) {
            Ok(StrOrVal::Str(s)) => serde_json::from_str(&s).map_err(serde::de::Error::custom),
            Ok(StrOrVal::Val(v)) => Ok(v),
            Err(e) => Err(e),
        }
        .map(Into::into)
    }
}

impl TypedData {
    /// Instantiate [`TypedData`] from a [`SolStruct`] that implements
    /// [`serde::Serialize`].
    pub fn from_struct<S: SolStruct + Serialize>(s: &S, domain: Option<Eip712Domain>) -> Self {
        let mut resolver = Resolver::from_struct::<S>();
        let domain = domain.unwrap_or_default();
        resolver.ingest_string(domain.encode_type()).expect("domain string always valid");
        Self {
            domain,
            resolver,
            primary_type: S::NAME.into(),
            message: serde_json::to_value(s).unwrap(),
        }
    }

    /// Returns the domain for this typed data.
    pub const fn domain(&self) -> &Eip712Domain {
        &self.domain
    }

    fn resolve(&self) -> Result<DynSolType> {
        self.resolver.resolve(&self.primary_type)
    }

    /// Coerce the message to the type specified by `primary_type`, using the
    /// types map as a resolver.
    pub fn coerce(&self) -> Result<DynSolValue> {
        let ty = self.resolve()?;
        ty.coerce_json(&self.message)
    }

    /// Calculates the [EIP-712 `typeHash`](https://eips.ethereum.org/EIPS/eip-712#rationale-for-typehash)
    /// for this value.
    ///
    /// This is defined as the Keccak-256 hash of the [`encodeType`](Self::encode_type) string.
    ///
    /// Fails if this type is not a struct.
    pub fn type_hash(&self) -> Result<B256> {
        self.encode_type().map(keccak256)
    }

    /// Calculates the [`hashStruct`](https://eips.ethereum.org/EIPS/eip-712#definition-of-hashstruct)
    /// for this value.
    ///
    /// Fails if this type is not a struct.
    pub fn hash_struct(&self) -> Result<B256> {
        let mut type_hash = self.type_hash()?.to_vec();
        type_hash.extend(self.encode_data()?);
        Ok(keccak256(type_hash))
    }

    /// Calculate the [`encodeData`] for this value.
    ///
    /// Fails if this type is not a struct.
    ///
    /// [`encodeData`]: https://eips.ethereum.org/EIPS/eip-712#definition-of-encodedata
    pub fn encode_data(&self) -> Result<Vec<u8>> {
        let s = self.coerce()?;
        self.resolver
            .encode_data(&s)?
            .ok_or_else(|| crate::Error::custom("EIP-712 primary type must be a struct"))
    }

    /// Calculate the [`encodeType`] for this value.
    ///
    /// Fails if this type is not a struct.
    ///
    /// [`encodeType`]: https://eips.ethereum.org/EIPS/eip-712#definition-of-encodetype
    pub fn encode_type(&self) -> Result<String> {
        self.resolver.encode_type(&self.primary_type)
    }

    /// `hashStruct` of the domain.
    ///
    /// When `types` contains `EIP712Domain`, the declared field list and order are used. The root
    /// definition is read directly, so unrelated `types` entries cannot change the domain hash.
    /// Only the five standard [`Eip712Domain`] fields are supported, each with its exact type
    /// spelling: `name` and `version` as `string`, `chainId` as `uint256`, `verifyingContract` as
    /// `address`, and `salt` as `bytes32`. Any other name or type, or a duplicate field, is an
    /// error.
    ///
    /// This is [`Eip712Domain::separator`] when `types.EIP712Domain` is omitted, when the
    /// declaration matches the canonical fields inferred from the populated [`Eip712Domain`]
    /// values, or when a declared standard field has no value.
    ///
    /// `from_struct` fixes the domain declaration at construction. Changes to declared values are
    /// hashed. Additional fields are ignored while all declared fields remain present. If a
    /// declared field is removed, hashing falls back to the populated domain fields.
    pub fn domain_separator(&self) -> Result<B256> {
        let Some(declared) = self.resolver.type_def(Eip712Domain::NAME) else {
            return Ok(self.domain.separator());
        };

        // Compare the declared struct itself. Dependency traversal is unnecessary: domain fields
        // are the standard Eip712Domain set, and unused entries such as `"string": []` must not
        // affect the digest.
        let encode_type = declared.eip712_encode_type();
        if encode_type == self.domain.encode_type() {
            return Ok(self.domain.separator());
        }

        let domain = &self.domain;
        let mut seen = [false; 5];
        let mut words: Vec<B256> = Vec::with_capacity(declared.props().len());
        for prop in declared.props() {
            let (i, word) = match (prop.name(), prop.type_name()) {
                ("name", "string") => (0, domain.name.as_deref().map(|s| keccak256(s.as_bytes()))),
                ("version", "string") => {
                    (1, domain.version.as_deref().map(|s| keccak256(s.as_bytes())))
                }
                ("chainId", "uint256") => (2, domain.chain_id.map(B256::from)),
                ("verifyingContract", "address") => {
                    (3, domain.verifying_contract.map(|addr| addr.into_word()))
                }
                ("salt", "bytes32") => (4, domain.salt),
                _ => {
                    return Err(crate::Error::custom(alloc::format!(
                        "unsupported EIP-712 domain field `{} {}`",
                        prop.type_name(),
                        prop.name()
                    )));
                }
            };
            if core::mem::replace(&mut seen[i], true) {
                return Err(crate::Error::custom(alloc::format!(
                    "duplicate EIP-712 domain field `{}`",
                    prop.name()
                )));
            }
            words.extend(word);
        }
        // A declared field with no value keeps the inferred separator.
        if words.len() != declared.props().len() {
            return Ok(self.domain.separator());
        }

        let mut encoded = keccak256(encode_type.as_bytes()).to_vec();
        for w in &words {
            encoded.extend_from_slice(w.as_slice());
        }
        Ok(keccak256(encoded))
    }

    /// Calculate the [EIP-712 signing hash](https://eips.ethereum.org/EIPS/eip-712#specification-of-the-eth_signtypeddata-json-rpc)
    /// for this value.
    /// Note that this does not **sign** the hash, only calculates it.
    ///
    /// This is the hash of the magic bytes 0x1901 concatenated with the domain
    /// separator and the `hashStruct` result:
    /// `keccak256("\x19\x01" ‖ domainSeparator ‖ hashStruct(message))`
    ///
    /// The domain separator is [`Self::domain_separator`].
    #[doc(alias = "sign_typed_data")]
    #[doc(alias = "hash_typed_data")]
    pub fn eip712_signing_hash(&self) -> Result<B256> {
        let mut buf = [0u8; 66];
        buf[0] = 0x19;
        buf[1] = 0x01;
        buf[2..34].copy_from_slice(self.domain_separator()?.as_slice());

        // compatibility with <https://github.com/MetaMask/eth-sig-util>
        let len = if self.primary_type != "EIP712Domain" {
            buf[34..].copy_from_slice(self.hash_struct()?.as_slice());
            66
        } else {
            34
        };

        Ok(keccak256(&buf[..len]))
    }
}

// Adapted tests from https://github.com/MetaMask/eth-sig-util/blob/dd8bd0e1ca7ca3ed81631b279b8e3a63a2b16b7f/src/sign-typed-data.test.ts
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, TypedData};
    use alloc::string::ToString;
    use alloy_primitives::{U256, hex};
    use alloy_sol_types::sol;
    use serde_json::json;

    #[test]
    fn test_round_trip_ser() {
        let json = json!({
            "types": {
                "EIP712Domain": []
            },
            "primaryType": "EIP712Domain",
            "domain": {},
            "message": {}
        });
        let typed_data: TypedData = serde_json::from_value(json.clone()).unwrap();
        let val = serde_json::to_value(typed_data).unwrap();
        assert_eq!(val, json);
    }

    #[test]
    fn test_full_domain() {
        let json = json!({
            "types": {
                "EIP712Domain": [
                    {
                        "name": "name",
                        "type": "string"
                    },
                    {
                        "name": "version",
                        "type": "string"
                    },
                    {
                        "name": "chainId",
                        "type": "uint256"
                    },
                    {
                        "name": "verifyingContract",
                        "type": "address"
                    },
                    {
                        "name": "salt",
                        "type": "bytes32"
                    }
                ]
            },
            "primaryType": "EIP712Domain",
            "domain": {
                "name": "example.metamask.io",
                "version": "1",
                "chainId": 1,
                "verifyingContract": "0x0000000000000000000000000000000000000000"
            },
            "message": {}
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        let hash = typed_data.eip712_signing_hash().unwrap();
        assert_eq!(
            hex::encode(&hash[..]),
            "122d1c8ef94b76dad44dcb03fa772361e20855c63311a15d5afe02d1b38f6077",
        );
    }

    #[test]
    fn test_minimal_message() {
        let json = json!({
            "types": {
                "EIP712Domain": []
            },
            "primaryType": "EIP712Domain",
            "domain": {},
            "message": {}
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        let hash = typed_data.eip712_signing_hash().unwrap();
        assert_eq!(
            hex::encode(&hash[..]),
            "8d4a3f4082945b7879e2b55f181c31a77c8c0a464b70669458abbaaf99de4c38",
        );
    }

    #[test]
    fn referenced_type_name_order() {
        let typed_data: TypedData = serde_json::from_value(json!({
            "types": {
                "EIP712Domain": [{ "name": "name", "type": "string" }],
                "P": [{ "name": "a", "type": "A" }, { "name": "b", "type": "A$" }],
                "A": [{ "name": "x", "type": "uint256" }],
                "A$": [{ "name": "y", "type": "uint256" }]
            },
            "primaryType": "P",
            "domain": { "name": "x" },
            "message": { "a": { "x": 1 }, "b": { "y": 2 } }
        }))
        .unwrap();

        // Sort names, where A precedes A$, rather than encodings, where A$(...) precedes A(...).
        // The primary type stays first even though its name sorts after both dependencies.
        let encoded = "P(A a,A$ b)A(uint256 x)A$(uint256 y)";
        assert_eq!(typed_data.encode_type().unwrap(), encoded);
    }

    #[test]
    fn primitive_primary_type_returns_error() {
        let json = json!({
            "types": {
                "EIP712Domain": [],
                "uint256": []
            },
            "primaryType": "uint256",
            "domain": {},
            "message": "1"
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        assert!(typed_data.hash_struct().is_err());
    }

    #[test]
    fn test_encode_custom_array_type() {
        let json = json!({
            "domain": {},
            "types": {
                "EIP712Domain": [],
                "Person": [
                    {
                        "name": "name",
                        "type": "string"
                    },
                    {
                        "name": "wallet",
                        "type": "address[]"
                    }
                ],
                "Mail": [
                    {
                        "name": "from",
                        "type": "Person"
                    },
                    {
                        "name": "to",
                        "type": "Person[]"
                    },
                    {
                        "name": "contents",
                        "type": "string"
                    }
                ]
            },
            "primaryType": "Mail",
            "message": {
                "from": {
                    "name": "Cow",
                    "wallet": [
                        "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826",
                        "0xDD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826"
                    ]
                },
                "to": [
                    {
                        "name": "Bob",
                        "wallet": [
                            "0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB"
                        ]
                    }
                ],
                "contents": "Hello, Bob!"
            }
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        let hash = typed_data.eip712_signing_hash().unwrap();
        assert_eq!(
            hex::encode(&hash[..]),
            "80a3aeb51161cfc47884ddf8eac0d2343d6ae640efe78b6a69be65e3045c1321",
        );
    }

    #[test]
    fn test_hash_typed_message_with_data() {
        let json = json!({
            "types": {
                "EIP712Domain": [
                    {
                        "name": "name",
                        "type": "string"
                    },
                    {
                        "name": "version",
                        "type": "string"
                    },
                    {
                        "name": "chainId",
                        "type": "uint256"
                    },
                    {
                        "name": "verifyingContract",
                        "type": "address"
                    }
                ],
                "Message": [
                    {
                        "name": "data",
                        "type": "string"
                    }
                ]
            },
            "primaryType": "Message",
            "domain": {
                "name": "example.metamask.io",
                "version": "1",
                "chainId": "1",
                "verifyingContract": "0x0000000000000000000000000000000000000000"
            },
            "message": {
                "data": "Hello!"
            }
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        let hash = typed_data.eip712_signing_hash().unwrap();
        assert_eq!(
            hex::encode(&hash[..]),
            "232cd3ec058eb935a709f093e3536ce26cc9e8e193584b0881992525f6236eef",
        );
    }

    #[test]
    fn test_hash_custom_data_type() {
        let json = json!({
            "domain": {},
            "types": {
                "EIP712Domain": [],
                "Person": [
                    {
                        "name": "name",
                        "type": "string"
                    },
                    {
                        "name": "wallet",
                        "type": "address"
                    }
                ],
                "Mail": [
                    {
                        "name": "from",
                        "type": "Person"
                    },
                    {
                        "name": "to",
                        "type": "Person"
                    },
                    {
                        "name": "contents",
                        "type": "string"
                    }
                ]
            },
            "primaryType": "Mail",
            "message": {
                "from": {
                    "name": "Cow",
                    "wallet": "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826"
                },
                "to": {
                    "name": "Bob",
                    "wallet": "0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB"
                },
                "contents": "Hello, Bob!"
            }
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        let hash = typed_data.eip712_signing_hash().unwrap();
        assert_eq!(
            hex::encode(&hash[..]),
            "25c3d40a39e639a4d0b6e4d2ace5e1281e039c88494d97d8d08f99a6ea75d775",
        );
    }

    #[test]
    fn test_hash_recursive_types() {
        let json = json!({
            "domain": {},
            "types": {
                "EIP712Domain": [],
                "Person": [
                    {
                        "name": "name",
                        "type": "string"
                    },
                    {
                        "name": "wallet",
                        "type": "address"
                    }
                ],
                "Mail": [
                    {
                        "name": "from",
                        "type": "Person"
                    },
                    {
                        "name": "to",
                        "type": "Person"
                    },
                    {
                        "name": "contents",
                        "type": "string"
                    },
                    {
                        "name": "replyTo",
                        "type": "Mail"
                    }
                ]
            },
            "primaryType": "Mail",
            "message": {
                "from": {
                    "name": "Cow",
                    "wallet": "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826"
                },
                "to": {
                    "name": "Bob",
                    "wallet": "0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB"
                },
                "contents": "Hello, Bob!",
                "replyTo": {
                    "to": {
                        "name": "Cow",
                        "wallet": "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826"
                    },
                    "from": {
                        "name": "Bob",
                        "wallet": "0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB"
                    },
                    "contents": "Hello!"
                }
            }
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        assert_eq!(typed_data.eip712_signing_hash(), Err(Error::CircularDependency("Mail".into())));
    }

    #[test]
    fn test_hash_nested_struct_array() {
        let json = json!({
            "types": {
                "EIP712Domain": [
                    {
                        "name": "name",
                        "type": "string"
                    },
                    {
                        "name": "version",
                        "type": "string"
                    },
                    {
                        "name": "chainId",
                        "type": "uint256"
                    },
                    {
                        "name": "verifyingContract",
                        "type": "address"
                    }
                ],
                "OrderComponents": [
                    {
                        "name": "offerer",
                        "type": "address"
                    },
                    {
                        "name": "zone",
                        "type": "address"
                    },
                    {
                        "name": "offer",
                        "type": "OfferItem[]"
                    },
                    {
                        "name": "startTime",
                        "type": "uint256"
                    },
                    {
                        "name": "endTime",
                        "type": "uint256"
                    },
                    {
                        "name": "zoneHash",
                        "type": "bytes32"
                    },
                    {
                        "name": "salt",
                        "type": "uint256"
                    },
                    {
                        "name": "conduitKey",
                        "type": "bytes32"
                    },
                    {
                        "name": "counter",
                        "type": "uint256"
                    }
                ],
                "OfferItem": [
                    {
                        "name": "token",
                        "type": "address"
                    }
                ],
                "ConsiderationItem": [
                    {
                        "name": "token",
                        "type": "address"
                    },
                    {
                        "name": "identifierOrCriteria",
                        "type": "uint256"
                    },
                    {
                        "name": "startAmount",
                        "type": "uint256"
                    },
                    {
                        "name": "endAmount",
                        "type": "uint256"
                    },
                    {
                        "name": "recipient",
                        "type": "address"
                    }
                ]
            },
            "primaryType": "OrderComponents",
            "domain": {
                "name": "Seaport",
                "version": "1.1",
                "chainId": "1",
                "verifyingContract": "0x00000000006c3852cbEf3e08E8dF289169EdE581"
            },
            "message": {
                "offerer": "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266",
                "offer": [
                    {
                        "token": "0xA604060890923Ff400e8c6f5290461A83AEDACec"
                    }
                ],
                "startTime": "1658645591",
                "endTime": "1659250386",
                "zone": "0x004C00500000aD104D7DBd00e3ae0A5C00560C00",
                "zoneHash": "0x0000000000000000000000000000000000000000000000000000000000000000",
                "salt": "16178208897136618",
                "conduitKey": "0x0000007b02230091a7ed01230072f7006a004d60a8d4e71d599b8104250f0000",
                "totalOriginalConsiderationItems": "2",
                "counter": "0"
            }
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();

        let hash = typed_data.eip712_signing_hash().unwrap();
        assert_eq!(
            hex::encode(&hash[..]),
            "0b8aa9f3712df0034bc29fe5b24dd88cfdba02c7f499856ab24632e2969709a8",
        );
    }

    #[test]
    fn from_sol_struct() {
        sol! {
            #[derive(Serialize, Deserialize)]
            struct MyStruct {
                string name;
                string otherThing;
            }
        }

        let s = MyStruct { name: "hello".to_string(), otherThing: "world".to_string() };

        let typed_data = TypedData::from_struct(&s, None);
        assert_eq!(typed_data.encode_type().unwrap(), "MyStruct(string name,string otherThing)");

        assert!(typed_data.resolver.contains_type_name("EIP712Domain"));
    }

    #[test]
    fn e2e_from_sol_struct() {
        sol! {
            #[derive(Serialize, Deserialize)]
            struct Person {
                string name;
                address wallet;
            }

            #[derive(Serialize, Deserialize)]
            struct Mail {
                Person from;
                Person to;
                string contents;
            }
        }

        let sender = Person {
            name: "Cow".to_string(),
            wallet: "0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826".parse().unwrap(),
        };
        let recipient = Person {
            name: "Bob".to_string(),
            wallet: "0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB".parse().unwrap(),
        };
        let mail = Mail { from: sender, to: recipient, contents: "Hello, Bob!".to_string() };

        let typed_data = TypedData::from_struct(&mail, None);

        let hash = typed_data.eip712_signing_hash().unwrap();
        assert_eq!(
            hex::encode(&hash[..]),
            "25c3d40a39e639a4d0b6e4d2ace5e1281e039c88494d97d8d08f99a6ea75d775",
        );
    }

    #[test]
    fn test_parse_type_with_colon_in_name() {
        // Test case from https://github.com/foundry-rs/foundry/issues/10765
        let json = json!({
            "types": {
                "EIP712Domain": [
                    {
                        "name": "name",
                        "type": "string"
                    },
                    {
                        "name": "version",
                        "type": "string"
                    },
                    {
                        "name": "chainId",
                        "type": "uint256"
                    },
                    {
                        "name": "verifyingContract",
                        "type": "address"
                    }
                ],
                "Test:Message": [
                    {
                        "name": "content",
                        "type": "string"
                    }
                ]
            },
            "primaryType": "Test:Message",
            "domain": {
                "name": "Test",
                "version": "1",
                "chainId": 1,
                "verifyingContract": "0x0000000000000000000000000000000000000000"
            },
            "message": {
                "content": "hello"
            }
        });

        let typed_data: TypedData = serde_json::from_value(json).unwrap();
        let _hash = typed_data.eip712_signing_hash().unwrap();
    }

    #[test]
    fn primary_types() {
        let get_typed_data = |primary: &str, set_types: bool| {
            let types = if set_types {
                json!({
                    primary: [
                        { "name": "whatever", "type": "string" }
                    ]
                })
            } else {
                json!({})
            };
            let json = json!({
                "types": types,
                "primaryType": primary,
                "domain": {},
                "message": {
                    "whatever": "hi"
                }
            });
            serde_json::from_value::<TypedData>(json).unwrap()
        };

        // Valid syntax.
        let valid: &[&str] = if cfg!(miri) { &["T"] } else { &["T", "T:U"] };
        for primary in valid {
            let typed_data = get_typed_data(primary, false);
            let err = typed_data.eip712_signing_hash().unwrap_err();
            assert_eq!(err, Error::missing_type(primary));

            let typed_data = get_typed_data(primary, true);
            let _hash = typed_data.eip712_signing_hash().unwrap();
        }

        // Invalid syntax, but still parses.
        // - `.` in the name is re-parsed as `uint8` for the enum hack;
        // - the rest are basic Solidity types;
        // Therefore the `try_as_basic_solidity` skips over them, returning `MissingType` because
        // the list of linearized types is empty.
        let invalid_parses: &[&str] =
            if cfg!(miri) { &["T.", "bool"] } else { &["T.", "T.U", "bool", "uint256"] };
        for primary in invalid_parses {
            let typed_data = get_typed_data(primary, false);
            let err = typed_data.eip712_signing_hash().unwrap_err();
            assert_eq!(err, Error::missing_type(primary));

            let typed_data = get_typed_data(primary, true);
            let err = typed_data.eip712_signing_hash().unwrap_err();
            assert!(err.to_string().contains("mismatch"), "{err}");
        }

        // Invalid syntax.
        let invalid: &[&str] = if cfg!(miri) {
            &["T[]", "(bool,string)"]
        } else {
            &["T[]", "string[]", "uint256[]", "(bool,string)", "(bool,string)[]"]
        };
        for primary in invalid {
            for set_types in [false, true] {
                let typed_data = get_typed_data(primary, set_types);
                let err = typed_data.eip712_signing_hash().unwrap_err();
                assert_eq!(err, Error::missing_type(primary));
            }
        }
    }

    #[test]
    fn missing_types() {
        let json = json!({
            "types": {
                "User": [
                    {
                        "name": "name",
                        "type": "Unknown"
                    },
                ]
            },
            "primaryType": "User",
            "domain": {}
        });
        let typed_data = serde_json::from_value::<TypedData>(json).unwrap();
        let expected_error = Error::missing_type("Unknown");

        let ty = typed_data.encode_type().unwrap_err();
        assert_eq!(ty, expected_error);

        let err = typed_data.eip712_signing_hash().unwrap_err();
        assert_eq!(err, expected_error);
    }

    fn typed_data(value: serde_json::Value) -> TypedData {
        serde_json::from_value(value).unwrap()
    }

    fn msg_data(mut types: serde_json::Value, domain: serde_json::Value) -> serde_json::Value {
        types["Msg"] = json!([{ "name": "x", "type": "uint256" }]);
        json!({
            "types": types,
            "primaryType": "Msg",
            "domain": domain,
            "message": { "x": 1 }
        })
    }

    #[test]
    fn declared_eip712_domain_hashes() {
        // Digests from `@metamask/eth-sig-util@11.0.0` V4, except omitted `EIP712Domain` and a
        // missing declared field, which keep main's inferred separator.
        let name_chain = json!({ "name": "X", "chainId": 1 });
        let reordered = json!([
            { "name": "chainId", "type": "uint256" },
            { "name": "name", "type": "string" }
        ]);
        let canonical = json!([
            { "name": "name", "type": "string" },
            { "name": "chainId", "type": "uint256" }
        ]);
        let cases = [
            (
                "reordered",
                msg_data(json!({ "EIP712Domain": reordered }), name_chain.clone()),
                "f725b969b98965d5fe543d92f54669997da4fea2a81101d6b3fb1833ed5c5aeb",
            ),
            (
                "reordered with unused primitive-named type",
                msg_data(json!({ "EIP712Domain": reordered, "string": [] }), name_chain.clone()),
                "f725b969b98965d5fe543d92f54669997da4fea2a81101d6b3fb1833ed5c5aeb",
            ),
            (
                "subset",
                msg_data(
                    json!({ "EIP712Domain": [{ "name": "name", "type": "string" }] }),
                    name_chain.clone(),
                ),
                "cfd20c3eb9bdaced1f434ee32088c63daff356ec0085ce8b3433308d6ab99903",
            ),
            (
                "canonical",
                msg_data(json!({ "EIP712Domain": canonical }), name_chain.clone()),
                "60a24aaf6638a0dd431820f0ae28e53b226c4e4cc5a61ffdf9d7e34d1e7108dd",
            ),
            (
                "omitted type",
                msg_data(json!({}), name_chain.clone()),
                "60a24aaf6638a0dd431820f0ae28e53b226c4e4cc5a61ffdf9d7e34d1e7108dd",
            ),
            (
                "missing declared field",
                msg_data(
                    json!({
                        "EIP712Domain": [
                            { "name": "name", "type": "string" },
                            { "name": "salt", "type": "bytes32" }
                        ]
                    }),
                    json!({ "name": "X" }),
                ),
                "cfd20c3eb9bdaced1f434ee32088c63daff356ec0085ce8b3433308d6ab99903",
            ),
            (
                "five-field reordered",
                msg_data(
                    json!({
                        "EIP712Domain": [
                            { "name": "salt", "type": "bytes32" },
                            { "name": "verifyingContract", "type": "address" },
                            { "name": "chainId", "type": "uint256" },
                            { "name": "version", "type": "string" },
                            { "name": "name", "type": "string" }
                        ]
                    }),
                    json!({
                        "name": "X",
                        "version": "1",
                        "chainId": "18446744073709551617",
                        "verifyingContract": "0xCcCcCcCcCcCcCcCcCcCcCcCcCcCcCcCcCcCcCcCc",
                        "salt": "0xabababababababababababababababababababababababababababababababab"
                    }),
                ),
                "82c5dfbb298bbf849bb9828a55a1a773a1513e08ab01df22755f15160afb715b",
            ),
            (
                "canonical with unused type referencing missing Foo",
                msg_data(
                    json!({
                        "EIP712Domain": canonical,
                        "string": [{ "name": "y", "type": "Foo" }]
                    }),
                    name_chain.clone(),
                ),
                "60a24aaf6638a0dd431820f0ae28e53b226c4e4cc5a61ffdf9d7e34d1e7108dd",
            ),
        ];

        let reordered_payload = msg_data(json!({ "EIP712Domain": reordered }), name_chain);
        for (name, value, expected) in &cases {
            let hash = typed_data(value.clone()).eip712_signing_hash().unwrap();
            assert_eq!(hex::encode(&hash[..]), *expected, "{name}");
        }

        let domain_only = typed_data(json!({
            "types": { "EIP712Domain": reordered },
            "primaryType": "EIP712Domain",
            "domain": { "name": "X", "chainId": 1 },
            "message": {}
        }));
        assert_eq!(
            hex::encode(domain_only.eip712_signing_hash().unwrap()),
            "c3eb9bff71f33092d73c437eed5fb8d41d956b2acd4d2f6d369bc03f2fd76b87",
        );

        let reordered_typed = typed_data(reordered_payload);
        let hash = reordered_typed.eip712_signing_hash().unwrap();
        let round_trip: TypedData =
            serde_json::from_value(serde_json::to_value(&reordered_typed).unwrap()).unwrap();
        assert_eq!(round_trip.eip712_signing_hash().unwrap(), hash);
    }

    #[test]
    fn declared_eip712_domain_errors() {
        let cases = [
            (
                "uint8 chainId",
                json!({
                    "EIP712Domain": [
                        { "name": "name", "type": "string" },
                        { "name": "chainId", "type": "uint8" }
                    ]
                }),
                json!({ "name": "X", "chainId": 256 }),
            ),
            (
                "unresolved Foo",
                json!({ "EIP712Domain": [{ "name": "name", "type": "Foo" }] }),
                json!({ "name": "X" }),
            ),
            (
                "function name",
                json!({ "EIP712Domain": [{ "name": "name", "type": "function" }] }),
                json!({ "name": "0x000000000000000000000000000000000000000000000000" }),
            ),
            (
                "enum chainId",
                json!({ "EIP712Domain": [{ "name": "chainId", "type": "Contract.Enum" }] }),
                json!({ "chainId": 1 }),
            ),
            (
                "string chainId",
                json!({ "EIP712Domain": [{ "name": "chainId", "type": "string" }] }),
                json!({ "chainId": "1" }),
            ),
            (
                "duplicate name",
                json!({
                    "EIP712Domain": [
                        { "name": "name", "type": "string" },
                        { "name": "name", "type": "string" }
                    ]
                }),
                json!({ "name": "X" }),
            ),
            (
                "uint chainId",
                json!({ "EIP712Domain": [{ "name": "chainId", "type": "uint" }] }),
                json!({ "chainId": 1 }),
            ),
            (
                "unknown field",
                json!({ "EIP712Domain": [{ "name": "nonce", "type": "uint256" }] }),
                json!({ "name": "X", "chainId": 1 }),
            ),
            (
                "missing field with invalid declaration",
                json!({
                    "EIP712Domain": [
                        { "name": "name", "type": "string" },
                        { "name": "foo", "type": "string" }
                    ]
                }),
                json!({}),
            ),
        ];

        for (label, types, domain) in cases {
            let hash = typed_data(msg_data(types, domain)).eip712_signing_hash();
            assert!(hash.is_err(), "{label}");
        }
    }

    #[test]
    fn from_struct_domain() {
        sol! {
            #[derive(Serialize, Deserialize)]
            struct Msg {
                uint256 x;
            }
        }

        let s = Msg { x: U256::from(1) };
        let domain = Eip712Domain {
            name: Some("X".into()),
            chain_id: Some(U256::from(1)),
            ..Default::default()
        };

        let mut td = TypedData::from_struct(&s, None);
        td.domain = domain.clone();
        // Declared `EIP712Domain()` from `from_struct(..., None)` wins over the later domain.
        let empty = TypedData::from_struct(&s, None);
        assert_eq!(td.eip712_signing_hash().unwrap(), empty.eip712_signing_hash().unwrap());

        assert_eq!(
            TypedData::from_struct(&s, Some(domain.clone())).eip712_signing_hash().unwrap(),
            SolStruct::eip712_signing_hash(&s, &domain),
        );
    }
}
