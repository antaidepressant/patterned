use super::error::ItemError;

/// A name in lowercase kebab-case, for example a folder name of the library or a context.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct KebabCase<'a>(&'a str);

impl<'a> KebabCase<'a> {
    pub(super) fn parse(name: &'a str) -> Result<Self, ItemError> {
        let kebab_case = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name.split('-').all(|word| {
                !word.is_empty()
                    && word
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            });

        if !kebab_case {
            return Err(ItemError::NotKebabCase {
                name: name.to_owned(),
            });
        }

        Ok(Self(name))
    }
}

#[cfg(test)]
mod tests {
    use super::KebabCase;
    use crate::item::error::ItemError;

    #[test]
    fn verbatim_kebab_case_parse() {
        let parse = KebabCase::parse;

        assert_eq!(
            parse("base64-values-2fa"),
            Ok(KebabCase("base64-values-2fa"))
        );
        assert_eq!(
            parse("Terse-docs"),
            Err(ItemError::NotKebabCase {
                name: "Terse-docs".to_owned(),
            }),
        );
        assert_eq!(
            parse("terse_docs"),
            Err(ItemError::NotKebabCase {
                name: "terse_docs".to_owned(),
            }),
        );
        assert_eq!(
            parse("terse--docs"),
            Err(ItemError::NotKebabCase {
                name: "terse--docs".to_owned(),
            }),
        );
        assert_eq!(
            parse("64-bit"),
            Err(ItemError::NotKebabCase {
                name: "64-bit".to_owned(),
            }),
        );
    }
}
