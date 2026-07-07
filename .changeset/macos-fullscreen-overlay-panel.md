---
"ganymede-app": patch
---

macOS : la fenêtre principale de Ganymède reste visible au-dessus de Dofus même lorsque le jeu est en plein écran natif macOS. La fenêtre est convertie en NSPanel (via tauri-nspanel) car une fenêtre Tauri classique ne peut pas s'afficher au-dessus du plein écran d'une autre application, même avec `alwaysOnTop`.
