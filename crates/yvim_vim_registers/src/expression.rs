//! Expression register evaluation.

/// Evaluate a simple mathematical expression.
///
/// Supports `+`, `-`, `*`, `/`, `%` with the usual precedence and left-to-right
/// associativity for operators of equal precedence. Division or modulo by zero
/// returns `None`.
pub fn evaluate_expression(expr: &str) -> String {
    let expr = expr.trim();
    if expr.is_empty() {
        return String::new();
    }
    if let Ok(n) = expr.parse::<i64>() {
        return n.to_string();
    }
    eval_simple_expr(expr).unwrap_or_else(|| expr.to_string())
}

fn eval_simple_expr(expr: &str) -> Option<String> {
    let tokens: Vec<&str> = expr.split_whitespace().collect();
    if tokens.len() < 3 || tokens.len().is_multiple_of(2) {
        return None;
    }

    let mut values: Vec<i64> = Vec::new();
    let mut ops: Vec<&str> = Vec::new();

    for (i, token) in tokens.iter().enumerate() {
        if i % 2 == 0 {
            values.push(token.parse::<i64>().ok()?);
        } else {
            ops.push(token);
        }
    }

    // First pass: * / %
    let mut reduced_values = Vec::new();
    let mut reduced_ops = Vec::new();
    reduced_values.push(values[0]);
    for (i, op) in ops.iter().enumerate() {
        let rhs = values[i + 1];
        let last = *reduced_values.last().expect("value stack underflow");
        match *op {
            "*" => {
                reduced_values.pop();
                reduced_values.push(last.checked_mul(rhs)?);
            }
            "/" => {
                if rhs == 0 {
                    return None;
                }
                reduced_values.pop();
                reduced_values.push(last.checked_div(rhs)?);
            }
            "%" => {
                if rhs == 0 {
                    return None;
                }
                reduced_values.pop();
                reduced_values.push(last.checked_rem(rhs)?);
            }
            _ => {
                reduced_values.push(rhs);
                reduced_ops.push(*op);
            }
        }
    }

    // Second pass: + -
    let mut result = reduced_values[0];
    for (i, op) in reduced_ops.iter().enumerate() {
        let rhs = reduced_values[i + 1];
        result = match *op {
            "+" => result.checked_add(rhs)?,
            "-" => result.checked_sub(rhs)?,
            _ => return None,
        };
    }

    Some(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_precedence() {
        assert_eq!(evaluate_expression("5 + 3 * 2"), "11");
        assert_eq!(evaluate_expression("10 - 6 / 2"), "7");
        assert_eq!(evaluate_expression("2 * 3 + 4 * 5"), "26");
    }

    #[test]
    fn test_simple_number() {
        assert_eq!(evaluate_expression("42"), "42");
    }

    #[test]
    fn test_empty() {
        assert_eq!(evaluate_expression(""), "");
    }

    #[test]
    fn test_divide_by_zero() {
        assert_eq!(evaluate_expression("10 / 0"), "10 / 0");
        assert_eq!(evaluate_expression("10 % 0"), "10 % 0");
    }

    #[test]
    fn test_left_to_right_same_precedence() {
        assert_eq!(evaluate_expression("10 - 3 + 2"), "9");
        assert_eq!(evaluate_expression("12 / 3 * 2"), "8");
    }

    #[test]
    fn test_negative_numbers() {
        assert_eq!(evaluate_expression("-5"), "-5");
        assert_eq!(evaluate_expression("-3 + 2"), "-1");
        assert_eq!(evaluate_expression("5 + -3"), "2");
    }

    #[test]
    fn test_malformed_expressions_return_input() {
        assert_eq!(evaluate_expression("1 +"), "1 +");
        assert_eq!(evaluate_expression("+"), "+");
        assert_eq!(evaluate_expression("1 + a"), "1 + a");
        assert_eq!(evaluate_expression("1 2 3"), "1 2 3");
    }

    #[test]
    fn test_whitespace_trimmed() {
        assert_eq!(evaluate_expression("  5 + 3 "), "8");
        assert_eq!(evaluate_expression("  42  "), "42");
    }

    #[test]
    fn test_modulo() {
        assert_eq!(evaluate_expression("10 % 3"), "1");
        assert_eq!(evaluate_expression("10 % 5"), "0");
    }

    #[test]
    fn test_overflow_returns_input() {
        // i64::MAX + 1 would overflow; the evaluator should return the original.
        let expr = format!("{} + 1", i64::MAX);
        assert_eq!(evaluate_expression(&expr), expr);
        let expr = format!("{} - 1", i64::MIN);
        assert_eq!(evaluate_expression(&expr), expr);
        let expr = format!("{} * 2", i64::MAX);
        assert_eq!(evaluate_expression(&expr), expr);
    }

    quickcheck::quickcheck! {
        fn prop_simple_binary_expression(a: i64, b: i64, op: u8) -> bool {
            let (expected, expr) = match op % 5 {
                0 => (a.checked_add(b), format!("{a} + {b}")),
                1 => (a.checked_sub(b), format!("{a} - {b}")),
                2 => (a.checked_mul(b), format!("{a} * {b}")),
                3 if b == 0 => (None, format!("{a} / {b}")),
                3 => (a.checked_div(b), format!("{a} / {b}")),
                4 if b == 0 => (None, format!("{a} % {b}")),
                4 => (a.checked_rem(b), format!("{a} % {b}")),
                _ => unreachable!(),
            };
            let result = evaluate_expression(&expr);
            match expected {
                Some(n) => result == n.to_string(),
                None => result == expr,
            }
        }
    }
}
