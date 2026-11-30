# PRM

**Project and Runtime Manager**

[日本語](#日本語) | [English](#english) | [简体中文](#简体中文) | [Español](#español)

---

# 日本語

**PRM — Project and Runtime Manager**

PRMは、新しい汎用プログラミング言語と、その開発環境・ツールチェーンの構築を目指すプロジェクトです。

> [!WARNING]
> **開発中のプロジェクトです**
>
> PRMは現在、初期開発段階にあります。
> 言語仕様、機能、アーキテクチャは現在も設計・実装中です。
>
> 現時点では実用環境での使用を想定していません。仕様変更や互換性のない変更が発生する可能性があります。

## 概要

PRMは、独自の汎用プログラミング言語を中心とした統合開発環境を目指しています。

プロジェクト管理、コンパイル、実行、パッケージ管理などを一つのツールチェーンに統合し、幅広い用途のソフトウェア開発を支援することを目標としています。

## 開発目標

- 独自の汎用プログラミング言語の開発
- 専用CLIによるプロジェクト管理
- コンパイラおよび実行環境の構築
- パッケージ・依存関係管理システムの開発
- クロスプラットフォーム開発環境の構築
- 将来的なアプリケーション開発フレームワークの提供

## 開発状況

PRMは現在、初期開発段階です。

CLIの基本構造とプロジェクト初期化機能を実装しています。

プログラミング言語本体、コンパイラ、ランタイムなどは、現在設計・開発を進めています。

## 実装状況

- [x] CLIの基本構造
- [x] プロジェクト初期化 (`prm init`)
- [ ] Gitリポジトリの自動初期化
- [ ] プロジェクト設定システム
- [ ] プログラミング言語の仕様策定
- [ ] インタプリタ / コンパイラ
- [ ] ランタイム環境
- [ ] パッケージ管理
- [ ] クロスプラットフォーム対応

## 利用方法

現在、一般利用向けのインストール手順は整備中です。

開発の進行に合わせて、導入方法や使用方法を公開する予定です。

## ライセンス

ライセンスについては `LICENSE` ファイルを参照してください。

---

# English

**PRM — Project and Runtime Manager**

> [!WARNING]
> **Work in Progress**
>
> PRM is currently in its early development stage.
> Its specifications, features, and architecture are still being designed and implemented.
>
> It is not ready for production use. Breaking changes and incomplete features are expected.

## Overview

PRM is an experimental project aiming to create an integrated development environment and toolchain centered around a new general-purpose programming language.

The goal is to provide a unified set of tools for project management, compilation, execution, and package management.

## Project Goals

- Develop an original general-purpose programming language.
- Provide a dedicated CLI for project management.
- Build a compiler and runtime environment.
- Develop a package and dependency management system.
- Support cross-platform software development.
- Eventually provide an application development framework.

## Development Status

PRM is currently in its early development stage.

The basic CLI structure and project initialization functionality have been implemented.

The programming language, compiler, and runtime are still being designed and developed.

## Implementation Progress

- [x] Basic CLI structure
- [x] Project initialization (`prm init`)
- [ ] Automatic Git repository initialization
- [ ] Project configuration system
- [ ] Programming language specification
- [ ] Interpreter / Compiler
- [ ] Runtime environment
- [ ] Package management
- [ ] Cross-platform support

## Getting Started

Installation instructions for general use are not yet available.

Documentation will be provided as development progresses.

## License

See the `LICENSE` file for license information.

---

# 简体中文

**PRM — Project and Runtime Manager**

> [!WARNING]
> **项目正在开发中**
>
> PRM目前处于早期开发阶段。其语言规范、功能和架构仍在设计与实现中。
>
> 目前尚不适合用于生产环境。未来可能发生重大变更及不兼容更新。

## 项目简介

PRM是一个实验性项目，旨在围绕一种全新的通用编程语言，构建一套完整的开发环境和工具链。

项目目标是将项目管理、编译、运行以及软件包管理整合到统一的工具链中。

## 开发目标

- 开发一种全新的通用编程语言
- 提供专用CLI项目管理工具
- 构建编译器和运行环境
- 开发软件包及依赖管理系统
- 支持跨平台软件开发
- 未来提供应用程序开发框架

## 开发状态

PRM目前处于早期开发阶段。

CLI的基本结构和项目初始化功能已经实现。

编程语言、编译器和运行时环境仍在设计和开发中。

## 实现进度

- [x] CLI基本结构
- [x] 项目初始化 (`prm init`)
- [ ] 自动初始化Git仓库
- [ ] 项目配置系统
- [ ] 编程语言规范
- [ ] 解释器 / 编译器
- [ ] 运行时环境
- [ ] 软件包管理
- [ ] 跨平台支持

## 使用方法

目前尚未提供面向普通用户的安装说明。

相关文档将在开发过程中逐步发布。

## 许可证

请参阅 `LICENSE` 文件。

---

# Español

**PRM — Project and Runtime Manager**

> [!WARNING]
> **Proyecto en desarrollo**
>
> PRM se encuentra actualmente en una etapa inicial de desarrollo.
> Sus especificaciones, funcionalidades y arquitectura todavía están en proceso de diseño e implementación.
>
> No está preparado para su uso en entornos de producción. Se esperan cambios importantes y posibles incompatibilidades.

## Descripción

PRM es un proyecto experimental cuyo objetivo es crear un entorno de desarrollo y una cadena de herramientas integrados en torno a un nuevo lenguaje de programación de propósito general.

El objetivo es unificar la gestión de proyectos, la compilación, la ejecución y la gestión de paquetes.

## Objetivos del proyecto

- Desarrollar un lenguaje de programación original de propósito general.
- Proporcionar una CLI dedicada a la gestión de proyectos.
- Crear un compilador y un entorno de ejecución.
- Desarrollar un sistema de gestión de paquetes y dependencias.
- Facilitar el desarrollo de software multiplataforma.
- Ofrecer en el futuro un framework para desarrollar aplicaciones.

## Estado del desarrollo

PRM se encuentra en una etapa inicial de desarrollo.

La estructura básica de la CLI y la función de inicialización de proyectos ya están implementadas.

El lenguaje de programación, el compilador y el entorno de ejecución siguen en fase de diseño y desarrollo.

## Progreso de implementación

- [x] Estructura básica de la CLI
- [x] Inicialización de proyectos (`prm init`)
- [ ] Inicialización automática de repositorios Git
- [ ] Sistema de configuración de proyectos
- [ ] Especificación del lenguaje
- [ ] Intérprete / Compilador
- [ ] Entorno de ejecución
- [ ] Gestión de paquetes
- [ ] Compatibilidad multiplataforma

## Primeros pasos

Las instrucciones de instalación para usuarios generales todavía no están disponibles.

La documentación se publicará a medida que avance el desarrollo.

## Licencia

Consulta el archivo `LICENSE` para obtener información sobre la licencia.
