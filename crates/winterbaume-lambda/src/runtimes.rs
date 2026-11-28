//! Lambda's runtime identifiers, and when AWS stops accepting retired ones.
//!
//! `CreateFunction` and `UpdateFunctionConfiguration` refuse a `Runtime`
//! outside the API's enum, and a retired runtime once its "block function
//! create" ( or "block function update" ) date has passed.  The dates are
//! those of AWS's deprecated-runtimes table
//! ( <https://docs.aws.amazon.com/lambda/latest/dg/runtime-support-policy.html>,
//! read 2026-11-30 ); projected dates of runtimes still supported are not
//! applied.

use chrono::NaiveDate;

/// The values of the `Runtime` enum of the Lambda API model, in its order.
pub const RUNTIMES: &[&str] = &[
    "nodejs",
    "nodejs4.3",
    "nodejs6.10",
    "nodejs8.10",
    "nodejs10.x",
    "nodejs12.x",
    "nodejs14.x",
    "nodejs16.x",
    "nodejs18.x",
    "nodejs20.x",
    "nodejs22.x",
    "nodejs24.x",
    "java8",
    "java8.al2",
    "java11",
    "java17",
    "java21",
    "java25",
    "python2.7",
    "python3.6",
    "python3.7",
    "python3.8",
    "python3.9",
    "python3.10",
    "python3.11",
    "python3.12",
    "python3.13",
    "python3.14",
    "dotnetcore1.0",
    "dotnetcore2.0",
    "dotnetcore2.1",
    "dotnetcore3.1",
    "dotnet6",
    "dotnet8",
    "dotnet10",
    "nodejs4.3-edge",
    "go1.x",
    "ruby2.5",
    "ruby2.7",
    "ruby3.2",
    "ruby3.3",
    "ruby3.4",
    "ruby4.0",
    "provided",
    "provided.al2",
    "provided.al2023",
    "nodejs26.x",
    "python3.15",
    "java8.al2023",
    "java11.al2023",
    "java17.al2023",
    "custom",
];

/// A retired runtime: the first days AWS refuses to create and to update
/// functions with it.
struct Retired {
    runtime: &'static str,
    block_create: (i32, u32, u32),
    block_update: (i32, u32, u32),
}

const fn retired(
    runtime: &'static str,
    block_create: (i32, u32, u32),
    block_update: (i32, u32, u32),
) -> Retired {
    Retired {
        runtime,
        block_create,
        block_update,
    }
}

/// AWS's deprecated runtimes that are in the enum ( container-only ones,
/// without block dates, are not ).
const RETIRED: &[Retired] = &[
    retired("dotnet8", (2027, 7, 29), (2027, 8, 31)),
    retired("python3.10", (2027, 7, 29), (2027, 8, 31)),
    retired("provided.al2", (2027, 7, 29), (2027, 8, 31)),
    retired("nodejs20.x", (2027, 7, 29), (2027, 8, 31)),
    retired("ruby3.2", (2027, 7, 29), (2027, 8, 31)),
    retired("python3.9", (2027, 7, 29), (2027, 8, 31)),
    retired("nodejs18.x", (2027, 7, 29), (2027, 8, 31)),
    retired("dotnet6", (2027, 7, 29), (2027, 8, 31)),
    retired("python3.8", (2027, 7, 29), (2027, 8, 31)),
    retired("nodejs16.x", (2027, 7, 29), (2027, 8, 31)),
    retired("java8", (2024, 2, 8), (2027, 8, 31)),
    retired("go1.x", (2024, 2, 8), (2027, 8, 31)),
    retired("provided", (2024, 2, 8), (2027, 8, 31)),
    retired("ruby2.7", (2024, 1, 9), (2027, 8, 31)),
    retired("nodejs14.x", (2024, 1, 9), (2027, 8, 31)),
    retired("python3.7", (2024, 1, 9), (2027, 8, 31)),
    retired("dotnetcore3.1", (2023, 4, 3), (2023, 5, 3)),
    retired("nodejs12.x", (2023, 3, 31), (2023, 4, 30)),
    retired("python3.6", (2022, 7, 18), (2022, 8, 29)),
    retired("dotnetcore2.1", (2022, 1, 5), (2022, 4, 13)),
    retired("nodejs10.x", (2021, 7, 30), (2022, 2, 14)),
    retired("ruby2.5", (2021, 7, 30), (2022, 3, 31)),
    retired("python2.7", (2021, 7, 15), (2022, 5, 30)),
    retired("nodejs8.10", (2020, 2, 4), (2020, 3, 6)),
    retired("nodejs4.3", (2020, 2, 3), (2020, 3, 5)),
    retired("nodejs4.3-edge", (2019, 3, 31), (2019, 4, 30)),
    retired("nodejs6.10", (2019, 7, 12), (2019, 8, 12)),
    retired("dotnetcore1.0", (2019, 6, 30), (2019, 7, 30)),
    retired("dotnetcore2.0", (2019, 4, 30), (2019, 5, 30)),
    retired("nodejs", (2016, 9, 30), (2016, 10, 31)),
];

/// The request a runtime is checked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeUse {
    CreateFunction,
    UpdateFunction,
}

/// Why a runtime is refused: the error type and message, as AWS sends them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeRefusal {
    pub error_type: &'static str,
    pub message: String,
}

/// Whether `runtime` may be given to `CreateFunction` or
/// `UpdateFunctionConfiguration` on `today`.
pub fn check_runtime(
    runtime: &str,
    usage: RuntimeUse,
    today: NaiveDate,
) -> Result<(), RuntimeRefusal> {
    if !RUNTIMES.contains(&runtime) {
        return Err(RuntimeRefusal {
            error_type: "ValidationException",
            message: format!(
                "1 validation error detected: Value '{runtime}' at 'runtime' failed to satisfy \
                 constraint: Member must satisfy enum value set: [{}]",
                RUNTIMES.join(", ")
            ),
        });
    }
    let Some(retired) = RETIRED.iter().find(|r| r.runtime == runtime) else {
        return Ok(());
    };
    let (year, month, day) = match usage {
        RuntimeUse::CreateFunction => retired.block_create,
        RuntimeUse::UpdateFunction => retired.block_update,
    };
    let blocked = NaiveDate::from_ymd_opt(year, month, day).is_some_and(|from| today >= from);
    if !blocked {
        return Ok(());
    }
    Err(RuntimeRefusal {
        error_type: "InvalidParameterValueException",
        message: format!(
            "The runtime parameter of {runtime} is no longer supported for creating or updating \
             AWS Lambda functions. We recommend you use the new runtime ({}) while creating or \
             updating functions.",
            successor(runtime)
        ),
    })
}

/// The newest runtime of `runtime`'s language.
fn successor(runtime: &str) -> &'static str {
    let end = runtime
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(runtime.len());
    match &runtime[..end] {
        "nodejs" => "nodejs26.x",
        "python" => "python3.15",
        "java" => "java25",
        "dotnet" | "dotnetcore" => "dotnet10",
        "ruby" => "ruby4.0",
        _ => "provided.al2023",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn supported_runtimes_are_accepted() {
        for runtime in [
            "nodejs22.x",
            "python3.13",
            "java21",
            "provided.al2023",
            "custom",
        ] {
            for usage in [RuntimeUse::CreateFunction, RuntimeUse::UpdateFunction] {
                assert_eq!(check_runtime(runtime, usage, day(2026, 11, 30)), Ok(()));
            }
        }
    }

    #[test]
    fn values_outside_the_enum_are_a_validation_error() {
        for runtime in ["nodejs23.x", "cobol85", "", "NODEJS22.X"] {
            let refusal =
                check_runtime(runtime, RuntimeUse::CreateFunction, day(2026, 11, 30)).unwrap_err();
            assert_eq!(refusal.error_type, "ValidationException");
            assert!(
                refusal
                    .message
                    .starts_with(&format!("1 validation error detected: Value '{runtime}'")),
                "{}",
                refusal.message
            );
        }
    }

    #[test]
    fn retired_runtimes_are_refused_from_their_block_dates() {
        let refusal =
            check_runtime("nodejs", RuntimeUse::CreateFunction, day(2026, 11, 30)).unwrap_err();
        assert_eq!(refusal.error_type, "InvalidParameterValueException");
        assert!(
            refusal
                .message
                .starts_with("The runtime parameter of nodejs is no longer supported"),
            "{}",
            refusal.message
        );
        assert!(
            refusal.message.contains("(nodejs26.x)"),
            "{}",
            refusal.message
        );

        // Creating is blocked before updating.
        let today = day(2026, 11, 30);
        assert!(check_runtime("go1.x", RuntimeUse::CreateFunction, today).is_err());
        assert_eq!(
            check_runtime("go1.x", RuntimeUse::UpdateFunction, today),
            Ok(())
        );
        // Deprecated, but not blocked yet.
        assert_eq!(
            check_runtime("nodejs18.x", RuntimeUse::CreateFunction, today),
            Ok(())
        );
        assert!(check_runtime("nodejs18.x", RuntimeUse::CreateFunction, day(2027, 7, 29)).is_err());
        assert!(
            check_runtime("dotnetcore3.1", RuntimeUse::UpdateFunction, today)
                .unwrap_err()
                .message
                .contains("(dotnet10)")
        );
    }

    #[test]
    fn every_retired_runtime_is_in_the_enum() {
        for retired in RETIRED {
            assert!(RUNTIMES.contains(&retired.runtime), "{}", retired.runtime);
        }
    }
}
