use std::process::Command;

use acvc_domain::{INTERNAL, INVALID_ARGUMENTS, IO_FAILURE, Result, UNKNOWN_TOOL, coded};
use serde_json::{Map, Value, json};

struct Field {
    name: &'static str,
    flag: &'static str,
    kind: Kind,
}

enum Kind {
    Optional,
    /// Required unless the named field is given.
    RequiredOr(&'static str),
    Repeated,
    RepeatedPositional,
    Positional,
    OptionalPositional,
    Choice(&'static [&'static str], Option<&'static str>),
    Number,
}

struct Tool {
    name: &'static str,
    description: &'static str,
    command: &'static [&'static str],
    fields: &'static [Field],
}

pub fn list_tools() -> Value {
    json!({ "tools": TOOLS.iter().map(schema).collect::<Vec<_>>() })
}

pub fn call(name: &str, arguments: &Value) -> Result<(bool, String)> {
    let tool = TOOLS
        .iter()
        .find(|tool| tool.name == name)
        .ok_or_else(|| coded(&UNKNOWN_TOOL, "unknown tool").ctx("tool", name))?;
    let input = match arguments {
        Value::Object(map) => map,
        Value::Null => &Map::new(),
        _ => {
            return Err(
                coded(&INVALID_ARGUMENTS, "tool arguments must be an object").ctx("tool", name),
            );
        }
    };
    let argv = argv_of(tool, input)?;
    let exe = std::env::current_exe()
        .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "exe"))?;
    let mut command = Command::new(exe);
    if let Some(repo) = optional(input, "repo")? {
        command.arg("--repo").arg(repo);
    }
    command.args(argv);
    let output = command.output().map_err(|err| {
        coded(&IO_FAILURE, err.to_string())
            .ctx("op", "spawn")
            .ctx("tool", name)
    })?;
    if output.status.success() {
        return Ok((false, String::from_utf8_lossy(&output.stdout).into_owned()));
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    Ok((true, failure_text(name, &output.status, stderr.trim())))
}

fn failure_text(tool: &str, status: &std::process::ExitStatus, stderr: &str) -> String {
    let coded_body = serde_json::from_str::<Value>(stderr)
        .is_ok_and(|body| body.get("code").is_some_and(Value::is_string));
    if coded_body {
        return stderr.to_string();
    }
    let err = coded(&INTERNAL, "tool process failed")
        .ctx("tool", tool)
        .ctx("status", status)
        .ctx("stderr", stderr);
    crate::error_body::body(&err).to_string()
}

fn argv_of(tool: &Tool, input: &Map<String, Value>) -> Result<Vec<String>> {
    let mut argv: Vec<String> = tool
        .command
        .iter()
        .map(|part| (*part).to_string())
        .collect();
    for field in tool.fields {
        match field.kind {
            Kind::Optional
            | Kind::RequiredOr(_)
            | Kind::Positional
            | Kind::OptionalPositional => {
                let Some(value) = optional(input, field.name)? else {
                    if let Kind::RequiredOr(other) = field.kind
                        && optional(input, other)?.is_none()
                    {
                        return Err(coded(&INVALID_ARGUMENTS, "missing required argument")
                            .ctx("tool", tool.name)
                            .ctx("field", field.name)
                            .ctx("or", other));
                    }
                    continue;
                };
                if !field.flag.is_empty() {
                    argv.push(field.flag.to_string());
                }
                argv.push(value);
            }
            Kind::Repeated => {
                for value in repeated(input, field.name)? {
                    argv.push(field.flag.to_string());
                    argv.push(value);
                }
            }
            Kind::RepeatedPositional => argv.extend(repeated(input, field.name)?),
            Kind::Choice(choices, default) => {
                let value = match (optional(input, field.name)?, default) {
                    (Some(value), _) => value,
                    (None, Some(value)) => value.to_string(),
                    (None, None) => continue,
                };
                if !choices.contains(&value.as_str()) {
                    return Err(coded(&INVALID_ARGUMENTS, "value is not one of the choices")
                        .ctx("tool", tool.name)
                        .ctx("field", field.name)
                        .ctx("valid", choices.join(" ")));
                }
                argv.push(field.flag.to_string());
                argv.push(value);
            }
            Kind::Number => {
                let Some(value) = input.get(field.name).filter(|value| !value.is_null()) else {
                    continue;
                };
                let Some(count) = value.as_u64() else {
                    return Err(coded(&INVALID_ARGUMENTS, "argument must be a whole number")
                        .ctx("tool", tool.name)
                        .ctx("field", field.name));
                };
                argv.push(field.flag.to_string());
                argv.push(count.to_string());
            }
        }
    }
    Ok(argv)
}

fn optional(input: &Map<String, Value>, name: &str) -> Result<Option<String>> {
    match input.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(coded(&INVALID_ARGUMENTS, "argument must be a string").ctx("field", name)),
    }
}

fn repeated(input: &Map<String, Value>, name: &str) -> Result<Vec<String>> {
    match input.get(name) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::String(value) => Ok(value.clone()),
                _ => Err(coded(&INVALID_ARGUMENTS, "argument must be a string").ctx("field", name)),
            })
            .collect(),
        Some(_) => Err(coded(&INVALID_ARGUMENTS, "argument must be an array").ctx("field", name)),
    }
}

fn schema(tool: &Tool) -> Value {
    let mut properties = Map::new();
    properties.insert(
        "repo".into(),
        json!({"type": "string", "description": "Repositório ACVC"}),
    );
    let mut required = Vec::new();
    let mut either = Vec::new();
    for field in tool.fields {
        let (type_name, items) = match field.kind {
            Kind::Number => ("integer", None),
            Kind::Repeated | Kind::RepeatedPositional => ("array", Some(json!({"type": "string"}))),
            Kind::Positional => {
                required.push(field.name);
                ("string", None)
            }
            Kind::RequiredOr(other) => {
                either = vec![json!({"required": [field.name]}), json!({"required": [other]})];
                ("string", None)
            }
            Kind::Optional | Kind::OptionalPositional | Kind::Choice(..) => ("string", None),
        };
        let mut spec = json!({"type": type_name});
        if let Some(items) = items {
            spec["items"] = items;
        }
        if let Kind::Choice(choices, default) = field.kind {
            spec["enum"] = json!(choices);
            if let Some(default) = default {
                spec["default"] = json!(default);
            }
        }
        if matches!(field.kind, Kind::Number) {
            spec["minimum"] = json!(0);
        }
        properties.insert(field.name.into(), spec);
    }
    let mut input = json!({"type": "object", "properties": properties, "required": required});
    if !either.is_empty() {
        input["anyOf"] = Value::Array(either);
    }
    json!({
        "name": tool.name,
        "description": tool.description,
        "inputSchema": input
    })
}

const fn opt(name: &'static str, flag: &'static str) -> Field {
    Field {
        name,
        flag,
        kind: Kind::Optional,
    }
}

const fn req_or(name: &'static str, flag: &'static str, other: &'static str) -> Field {
    Field {
        name,
        flag,
        kind: Kind::RequiredOr(other),
    }
}

const fn rep(name: &'static str, flag: &'static str) -> Field {
    Field {
        name,
        flag,
        kind: Kind::Repeated,
    }
}

const fn pos_rep(name: &'static str) -> Field {
    Field {
        name,
        flag: "",
        kind: Kind::RepeatedPositional,
    }
}

const fn pos(name: &'static str) -> Field {
    Field {
        name,
        flag: "",
        kind: Kind::Positional,
    }
}

const fn pos_opt(name: &'static str) -> Field {
    Field {
        name,
        flag: "",
        kind: Kind::OptionalPositional,
    }
}

const fn choice(
    name: &'static str,
    flag: &'static str,
    choices: &'static [&'static str],
    default: Option<&'static str>,
) -> Field {
    Field {
        name,
        flag,
        kind: Kind::Choice(choices, default),
    }
}

const fn number(name: &'static str, flag: &'static str) -> Field {
    Field {
        name,
        flag,
        kind: Kind::Number,
    }
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "init",
        description: "Cria um repositório ACVC",
        command: &["init"],
        fields: &[],
    },
    Tool {
        name: "campaign_create",
        description: "Cria uma campanha",
        command: &["campaign", "create"],
        fields: &[pos("name"), rep("metrics", "--metric")],
    },
    Tool {
        name: "campaign_list",
        description: "Lista campanhas",
        command: &["campaign", "list"],
        fields: &[],
    },
    Tool {
        name: "seed",
        description: "Grava a primeira variante de uma pasta",
        command: &["seed"],
        fields: &[
            opt("campaign", "--campaign"),
            opt("path", "--path"),
            opt("premise", "--premise"),
            rep("assumptions", "--assumption"),
            opt("intent", "--intent"),
            opt("agent", "--agent"),
        ],
    },
    Tool {
        name: "materialize",
        description: "Materializa uma variante numa pasta",
        command: &["materialize"],
        fields: &[opt("variant", "--variant"), opt("into", "--into")],
    },
    Tool {
        name: "status",
        description: "Mostra o estado da pasta de trabalho",
        command: &["status"],
        fields: &[opt("workspace", "--workspace")],
    },
    Tool {
        name: "record",
        description: "Grava uma variante a partir da pasta",
        command: &["record"],
        fields: &[
            opt("workspace", "--workspace"),
            opt("edge", "--edge"),
            opt("premise", "--premise"),
            rep("assumptions", "--assumption"),
            opt("revises", "--revises"),
            opt("intent", "--intent"),
            opt("agent", "--agent"),
            rep("parents", "--parent"),
        ],
    },
    Tool {
        name: "score",
        description: "Regista medições de uma variante",
        command: &["score"],
        fields: &[
            opt("variant", "--variant"),
            req_or("key", "--key", "from_trace"),
            opt("from_trace", "--from-trace"),
            rep("metrics", "--metric"),
        ],
    },
    Tool {
        name: "reject",
        description: "Rejeita uma variante",
        command: &["reject"],
        fields: &[opt("variant", "--variant"), opt("reason", "--reason")],
    },
    Tool {
        name: "compare",
        description: "Compara duas variantes",
        command: &["compare"],
        fields: &[pos("left"), pos("right")],
    },
    Tool {
        name: "file_diff",
        description: "Mostra o diff de um arquivo entre duas variantes",
        command: &["file-diff"],
        fields: &[pos("left"), pos("right"), opt("path", "--path")],
    },
    Tool {
        name: "frontier",
        description: "Lista a fronteira de Pareto",
        command: &["frontier"],
        fields: &[opt("campaign", "--campaign")],
    },
    Tool {
        name: "recall",
        description: "Busca variantes pelo texto",
        command: &["recall"],
        fields: &[opt("campaign", "--campaign"), opt("query", "--query")],
    },
    Tool {
        name: "why",
        description: "Mostra premissa, pais, trials e promoções de uma ou mais variantes",
        command: &["why"],
        fields: &[pos_opt("variant"), pos_rep("variants")],
    },
    Tool {
        name: "backtrack",
        description: "Volta ao pai de uma variante",
        command: &["backtrack"],
        fields: &[pos("variant"), opt("into", "--into")],
    },
    Tool {
        name: "pack",
        description: "Empacota blobs frios",
        command: &["pack"],
        fields: &[],
    },
    Tool {
        name: "serve",
        description: "Publica o repositório no protocolo remoto",
        command: &["serve"],
        fields: &[opt("bind", "--bind")],
    },
    Tool {
        name: "push",
        description: "Envia uma variante para outro repositório",
        command: &["push"],
        fields: &[
            opt("to", "--to"),
            opt("variant", "--variant"),
            opt("campaign", "--campaign"),
        ],
    },
    Tool {
        name: "fetch",
        description: "Recebe uma variante de outro repositório",
        command: &["fetch"],
        fields: &[
            opt("from", "--from"),
            opt("variant", "--variant"),
            opt("campaign", "--campaign"),
        ],
    },
    Tool {
        name: "promote",
        description: "Exporta uma variante para uma pasta ou um commit git",
        command: &["promote"],
        fields: &[
            opt("variant", "--variant"),
            opt("dest", "--dest"),
            opt("git", "--git"),
        ],
    },
    Tool {
        name: "tui",
        description: "Abre o visor no terminal",
        command: &["tui"],
        fields: &[],
    },
    Tool {
        name: "web",
        description: "Abre a página da campanha",
        command: &["web"],
        fields: &[opt("bind", "--bind")],
    },
    Tool {
        name: "obsidian",
        description: "Instala o visor no vault e aponta o repositório. Sem copiar o plugin à mão.",
        command: &["obsidian"],
        fields: &[opt("vault", "--vault")],
    },
    Tool {
        name: "context",
        description: "Lê a campanha antes de agir. view summary (padrão): fronteira, rejeitadas, sem medição e o próximo passo, com ids curtos; tree: uma tabela de todas as hipóteses; full: o mapa completo, grande",
        command: &["context"],
        fields: &[
            opt("campaign", "--campaign"),
            choice(
                "view",
                "--view",
                &["summary", "tree", "full"],
                Some("summary"),
            ),
            number("limit", "--limit"),
            number("depth", "--depth"),
            choice("ids", "--ids", &["short", "full"], None),
        ],
    },
    Tool {
        name: "guide",
        description: "Como usar o ACVC: o que uma hipótese precisa dizer, quando chamar cada comando, exemplo",
        command: &["guide"],
        fields: &[],
    },
    Tool {
        name: "assistant",
        description: "Devolve o contrato operacional no idioma do computador. Quem tem o MCP do ASB envia documents para rag.index",
        command: &["assistant"],
        fields: &[opt("part", "--part")],
    },
    Tool {
        name: "spend",
        description: "Registra tokens consumidos na campanha sem mudar a identidade da hipótese",
        command: &["spend"],
        fields: &[
            opt("campaign", "--campaign"),
            opt("tokens", "--tokens"),
            opt("note", "--note"),
            opt("agent", "--agent"),
        ],
    },
];

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    use super::*;

    #[test]
    fn child_failure_text_is_always_a_coded_body() {
        let status = ExitStatus::from_raw(256);
        let coded_body = r#"{"code":"campaign_not_found","error":"campaign not found"}"#;
        assert_eq!(failure_text("frontier", &status, coded_body), coded_body);

        let body: Value =
            serde_json::from_str(&failure_text("frontier", &status, "thread panicked")).unwrap();
        assert_eq!(body["code"], "internal");
        assert_eq!(body["context"]["tool"], "frontier");
        assert_eq!(body["context"]["stderr"], "thread panicked");
    }
}
