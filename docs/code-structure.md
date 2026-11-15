# Estructura actual del código

Este documento muestra la estructura del proyecto en el estado actual.

## Archivos

```mermaid
flowchart TD
    Main["src/main.rs<br/>Punto de entrada"]
    Model["src/model.rs<br/>Tipos del dominio"]
    Checks["src/checks/mod.rs<br/>Módulos de checks"]
    Passwd["src/checks/passwd.rs<br/>Parser de /etc/passwd"]

    Main --> Model
    Main --> Checks
    Checks --> Passwd
    Passwd --> Model
```

## Flujo actual del parser

```mermaid
flowchart LR
    Input["&str<br/>línea de /etc/passwd"]
    Split["Separar por ':'"]
    Count{"¿Tiene 7 campos?"}
    Error["Err(ParseError::InvalidFieldCount)"]
    Parse["Convertir username, UID, GID, home y shell"]
    Entry["Ok(PasswdEntry)"]

    Input --> Split --> Count
    Count -- "No" --> Error
    Count -- "Sí" --> Parse --> Entry
```

## Tipos del modelo

```mermaid
classDiagram
    class Status {
        Pass
        Warn
        Info
        Error
    }

    class Category {
        Ssh
        Users
        Permissions
    }

    class CheckResult {
        String id
        Category category
        Status status
        String message
        Option~String~ recommendation
    }

    class PasswdEntry {
        String username
        u32 uid
        u32 gid
        String home
        String shell
    }

    class ParseError {
        InvalidFieldCount
        EmptyUsername
        InvalidUid
        InvalidGid
    }

    CheckResult --> Status
    CheckResult --> Category
    PasswdEntry ..> ParseError : puede producir
```
