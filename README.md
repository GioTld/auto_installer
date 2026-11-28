# auto_installer

Instalador automático en Rust para Windows que verifica e instala prerequisitos (`Go >= 1.21`, `Node.js >= 18`, `npm`), clona [MikuMikuBeam](https://github.com/sammwyy/MikuMikuBeam), genera los archivos requeridos (`data/proxies.txt` y `data/uas.txt`), configura una tarea programada en Windows para actualizar los proxies cada 6 horas y ejecuta `make prepare`, `make all` y `make cli`.

## Compilación para Windows (desde Linux)

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

El ejecutable se generará en `target/x86_64-pc-windows-gnu/release/auto_installer.exe`.

## Requisitos en el equipo destino (Windows)

- Windows 10 / 11.
- Ejecutar con permisos de administrador.
- El instalador verifica e instala automáticamente `winget`, `git`, `make`, `Go >= 1.21`, `Node.js >= 18` y `npm` si faltan.

## Aviso legal

Este proyecto está hecho únicamente con **propósitos educacionales**. No me hago responsable del uso que se le dé a este software.
