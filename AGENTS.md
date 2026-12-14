# AGENTS.md

## Descripción del proyecto

Este proyecto es una **app de escritorio (desktop) de gestión de bases de datos**.

Está escrito en Rust y utiliza:
- [egui](https://github.com/emilk/egui) / [eframe](https://github.com/emilk/egui/tree/master/eframe) para la interfaz gráfica.
- [tokio] para ejecución asíncrona.
- [sqlx] para el acceso a bases de datos.

El punto de entrada de la aplicación es `src/main.rs`.

## Reglas para el agente

### 1. No instalar crates de Cargo

El agente **no debe instalar, agregar ni actualizar crates de Cargo** (dependencias en `Cargo.toml` ni ejecutar `cargo add`, `cargo install`, etc.).

Si una tarea requiere una dependencia nueva o una versión diferente de una existente:
1. No modifiques `Cargo.toml` ni `Cargo.lock`.
2. Informa al usuario qué crates son necesarias y por qué.
3. Espera a que el usuario las instale manualmente antes de continuar.

### 2. Organización del código por responsabilidad

- Separa estrictamente la **lógica de negocio (core)** del **código de la interfaz gráfica**.
- Toda la lógica de acceso a datos, consultas SQL, conexiones a bases de datos y reglas de negocio debe vivir en módulos independientes de `egui`/`eframe` (por ejemplo en `src/core/` o `src/logic/`).
- El código de la interfaz (`src/main.rs` y módulos de UI) solo debe encargarse de mostrar datos y capturar eventos del usuario, delegando el procesamiento a la capa core.
- No mezcles consultas de base de datos ni lógica de dominio dentro de los componentes de interfaz.

### 3. Código y pruebas

- Puedes editar el código fuente en `src/`.
- Puedes ejecutar `cargo build`, `cargo check` y `cargo test` para verificar el proyecto, siempre que las dependencias ya estén declaradas en `Cargo.toml`.
- No agregues nuevas dependencias sin la autorización explícita del usuario.

### 4. Idioma de los textos visibles

- Todos los textos visibles de la aplicación (etiquetas, botones, headings, placeholders, mensajes, etc.) deben estar en **inglés**.
- No uses español ni ningún otro idioma en cadenas de texto de la UI.

## Cómo ejecutar

```bash
cargo run
```

## Estructura relevante

- `Cargo.toml` — manifiesto del proyecto y dependencias (no modificar sin consultar al usuario).
- `Cargo.lock` — archivo generado automáticamente por Cargo (editar manualmente solo si es estrictamente necesario y bajo instrucción del usuario).
- `src/main.rs` — punto de entrada de la app de escritorio.
