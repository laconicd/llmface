# Architecture & Design

This document details the architectural decisions and design patterns used in **LLM Face**.

## 🏗️ Clean Architecture

The project is organized into four distinct layers, with dependency rules strictly pointing inwards (Presentation/Infrastructure -> Application -> Domain).

### Layers

1.  **Domain** (`src/domain`)
    *   **Role**: The core of the application. Contains business entities and interface definitions.
    *   **Dependencies**: None. Pure Rust code.
    *   **Examples**: `Message`, `ChatConfig`, `ChatRepository` (trait).

2.  **Application** (`src/application`)
    *   **Role**: Orchestrates business use cases.
    *   **Dependencies**: Depends only on `Domain`.
    *   **Examples**: `process_chat_message` (Use Case).

3.  **Infrastructure** (`src/infrastructure`)
    *   **Role**: Implements interfaces defined in Domain. Handles external details like API calls or LocalStorage.
    *   **Dependencies**: Depends on `Domain`.
    *   **Examples**: `LmStudioRepository` (implements `ChatRepository`).

4.  **Presentation** (`src/presentation`)
    *   **Role**: Handles UI and user interaction.
    *   **Dependencies**: Depends on `Application` and `Domain`.
    *   **Examples**: `Chat`, `Settings`, `Components`.

---

## 🎨 Design Patterns

### MVVM (Model-View-ViewModel)

The Presentation layer utilizes the **MVVM** pattern to separate UI logic from business data, specifically in the Chat component.

*   **Model**: `Message` (Domain Entity). The raw data source.
*   **View**: `ChatMessageList` (Component). A "dumb" component that only knows how to render data. It does not contain business logic.
*   **ViewModel**: `ChatMessageViewModel`. A struct that transforms Model data into a format ready for the View (e.g., resolving avatar URLs, determining CSS classes).
*   **Binding**: The `Chat` container maps `Model` to `ViewModel` using Leptos `Memo` signals, ensuring the View automatically updates when the Model changes.

### Repository Pattern

Data access is abstracted behind the **Repository Pattern**.

*   **Interface**: `ChatRepository` (in Domain) defines *what* operations are available.
*   **Implementation**: `LmStudioRepository` (in Infrastructure) defines *how* to fetch data (e.g., via `fetch` API).
*   **Benefit**: The Application layer is decoupled from the specific data source (LMStudio), making it easy to swap backends or mock data for testing.

---

## 📂 Directory Structure

```
src/
├── domain/           # Entities & Interfaces (Core)
├── application/      # Use Cases (Business Logic)
├── infrastructure/   # Implementations (External Adapters)
└── presentation/     # UI Components (Leptos)
    ├── chat/         # Chat Feature Module
    │   ├── mod.rs          # Module exports
    │   ├── content.rs      # Main Container (MVVM Glue)
    │   ├── view_model.rs   # ViewModel definitions
    │   ├── message_list.rs # View Component
    │   └── ...
    └── ...
```
