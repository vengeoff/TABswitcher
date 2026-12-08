import AppKit
import SwiftUI

struct HotkeysView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        Form {
            Section {
                row("Исправить последнее слово", \.hotkeyConvertLast)
                row("Исправить выделенный текст", \.hotkeyConvertSelection)
                row("Транслитерировать выделенный текст", \.hotkeyTransliterate)
                row("Сменить регистр выделенного текста", \.hotkeyToggleCase)
                row("Пауза", \.hotkeyPause)
            } footer: {
                Text("Нажмите на поле, затем нужное сочетание. Esc отменяет запись.")
                    .foregroundStyle(.secondary)
            }
            if let error = model.error {
                Section { ErrorText(error) }
            }
        }
        .formStyle(.grouped)
    }

    private func row(_ title: String, _ key: WritableKeyPath<FfiSettings, String>) -> some View {
        LabeledContent(title) { HotkeyField(value: model.binding(key)) }
    }
}

/// Records `"<mods>+<keycode>"` while active; the menu offers double Shift and "off".
struct HotkeyField: View {
    @Binding var value: String
    @State private var monitor: Any?

    var body: some View {
        HStack(spacing: 4) {
            Button {
                monitor == nil ? record() : stop()
            } label: {
                Text(monitor == nil ? Hotkey.display(value) : "Нажмите сочетание…")
                    .frame(minWidth: 130)
            }
            Menu {
                Button("Двойной Shift") { value = "double:shift" }
                Button("Отключить") { value = "" }
            } label: {
                Image(systemName: "ellipsis.circle")
            }
            .menuStyle(.borderlessButton)
            .menuIndicator(.hidden)
            .fixedSize()
            .accessibilityLabel("Другие варианты")
        }
        .onDisappear(perform: stop)
    }

    private func record() {
        monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { event in
            MainActor.assumeIsolated {
                if let s = Hotkey.encode(flags: event.modifierFlags, keyCode: event.keyCode) {
                    value = s
                    stop()
                } else if event.keyCode == 53 {
                    stop()
                }
            }
            return nil
        }
    }

    private func stop() {
        if let monitor { NSEvent.removeMonitor(monitor) }
        monitor = nil
    }
}

enum Hotkey {
    /// Mods in the order the core expects, with their display symbols.
    private static let mods: [(String, NSEvent.ModifierFlags, String)] = [
        ("cmd", .command, "⌘"), ("ctrl", .control, "⌃"), ("opt", .option, "⌥"), ("shift", .shift, "⇧"),
    ]
    /// Display order used by macOS menus.
    private static let displayOrder = ["ctrl", "opt", "shift", "cmd"]

    static func encode(flags: NSEvent.ModifierFlags, keyCode: UInt16) -> String? {
        let names = mods.filter { flags.contains($0.1) }.map(\.0)
        guard !names.isEmpty, keyCode < 128 else { return nil }
        return (names + [String(keyCode)]).joined(separator: "+")
    }

    static func display(_ s: String) -> String {
        if s.isEmpty { return "Не задано" }
        if s == "double:shift" { return "Двойной Shift" }
        var parts = s.split(separator: "+").map(String.init)
        guard let code = parts.popLast().flatMap(UInt16.init) else { return s }
        let symbols = displayOrder.filter(parts.contains).compactMap { n in mods.first { $0.0 == n }?.2 }
        return symbols.joined() + key(code)
    }

    /// US ANSI key names by virtual keycode (keycodes are layout-independent).
    private static func key(_ code: UInt16) -> String {
        let ansi = Array("ASDFHGZXCV§BQWERYT123465=97-80]OU[IP↩LJ'K;\\,/NM.⇥")
        if Int(code) < ansi.count { return String(ansi[Int(code)]) }
        let named: [UInt16: String] = [
            49: "Пробел", 50: "`", 51: "⌫", 53: "⎋", 117: "⌦", 115: "↖", 119: "↘", 116: "⇞", 121: "⇟",
            123: "←", 124: "→", 125: "↓", 126: "↑",
            122: "F1", 120: "F2", 99: "F3", 118: "F4", 96: "F5", 97: "F6",
            98: "F7", 100: "F8", 101: "F9", 109: "F10", 103: "F11", 111: "F12",
        ]
        return named[code] ?? "#\(code)"
    }

    #if DEBUG
    static func selfCheck() {
        assert(display("ctrl+opt+17") == "⌃⌥T")
        assert(display("opt+shift+49") == "⌥⇧Пробел")
        assert(display("ctrl+opt+35") == "⌃⌥P")
        assert(display("cmd+shift+48") == "⇧⌘⇥")
        assert(display("double:shift") == "Двойной Shift")
        assert(encode(flags: [.shift, .option, .control, .command], keyCode: 8) == "cmd+ctrl+opt+shift+8")
        assert(encode(flags: [], keyCode: 8) == nil)
        assert(encode(flags: .command, keyCode: 200) == nil)
    }
    #endif
}
