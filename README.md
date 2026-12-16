# Sticky — Your Ideas, Your Space.

**Sticky is a native Windows desktop application designed to help you organize ideas, manage projects, and collaborate through an infinite, interactive canvas.**

It transforms the way you work with information by bringing notes, drawings, images, connections, and discussions together in one flexible workspace. Instead of organizing everything into rigid documents and folders, Sticky gives you a visual environment where ideas can take shape naturally.

## An Infinite Workspace

Every project in Sticky has its own canvas — a space where you can freely create, arrange, and connect your ideas.

- Create and organize sticky notes across an infinite canvas.
- Add drawings, images, shapes, and directional connections.
- Move, resize, group, copy, and arrange multiple notes.
- Write and format text directly inside notes.
- Add comments and discussions to individual notes.
- Navigate your workspace using smooth panning, zooming, and a minimap.
- Search through note titles and content.
- Undo and redo actions whenever you need to.

Your workspace is not limited by predefined layouts. You decide how your ideas are organized.

## Three Distinct Interface Styles

Sticky offers three different visual experiences, each designed around a different approach to productivity.

**Minimalist**

A clean and focused interface with neutral surfaces, subtle highlights, compact navigation, and modern typography. Designed to keep your attention on your work.

**Luma Glass**

A visual style built around translucent surfaces, soft depth, background blur, and subtle light effects. Its floating panels create a layered desktop experience.

**Terminal Workspace**

A monochromatic interface inspired by developer tools and command-line environments. It features monospace typography, square controls, compact project lists, and a minimal visual language.

All three styles support light and dark themes, allowing you to choose the environment that feels right.

## Local-First by Design

Your projects belong to you.

Sticky stores its data locally using SQLite, with database encryption powered by SQLCipher. Your workspace is protected by a master password, which is verified using Argon2.

Privacy-oriented features include:

- Encrypted local project storage.
- Password-protected access to your workspace.
- Encrypted database backups.
- Local project management without requiring a cloud account.
- Persistent user data across application updates and uninstallation.

Your projects remain on your device unless you explicitly choose to share a board.

## Collaboration and Sharing

Sticky also supports real-time collaboration over a local network.

You can share an individual board, allowing other devices to connect to its workspace. Devices can be discovered through mDNS or connected directly using an IPv4 address. Radmin VPN can also be used for connections between remote devices.

Changes are synchronized through WebSocket communication, including notes, drawings, formatting, and other supported board content.

Sharing is disabled by default and can be stopped at any time.

## Export and Data Management

Your work should never be trapped inside one application.

Sticky provides several ways to preserve and share your projects:

- Export entire boards or selected content as PNG images.
- Export note content as structured text.
- Create encrypted database backups.
- Restore projects from existing backups.
- Preserve project data independently of application updates.

## Built for Windows

Sticky is a native Windows desktop application developed in Rust. It combines local data storage, an interactive workspace, customizable interface styles, and desktop-native interactions into one application.

From its animated startup screen to its canvas interactions, Sticky is designed to feel like a cohesive desktop product rather than a web page inside a window.

## The Idea Behind Sticky

Sticky is built around a simple principle:

**Ideas should have room to grow.**

Whether you are planning a project, collecting references, writing down thoughts, drawing concepts, or working with other people, Sticky gives you a flexible space to bring everything together.

No rigid structure. No unnecessary complexity. Just your ideas, organized your way.

**Sticky — Make Space for Ideas.**
