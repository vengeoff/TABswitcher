import AppKit
import SwiftUI

struct AppsView: View {
    @Environment(AppModel.self) private var model
    @State private var selection = Set<String>()

    private var excluded: [String] { model.settings.excludedApps }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("В этих приложениях Tab Switcher ничего не исправляет.").foregroundStyle(.secondary)
            List(excluded, id: \.self, selection: $selection) { id in
                HStack(spacing: 8) {
                    Image(nsImage: icon(id)).resizable().frame(width: 20, height: 20).accessibilityHidden(true)
                    Text(name(id))
                    Spacer()
                    Text(id).foregroundStyle(.secondary).lineLimit(1)
                }
            }
            .onDeleteCommand(perform: remove)
            .overlay {
                if excluded.isEmpty { Text("Исключённых приложений нет").foregroundStyle(.secondary) }
            }
            HStack {
                Menu("Добавить") {
                    ForEach(runningApps(), id: \.0) { id, name in
                        Button(name) { add(id) }
                    }
                    Divider()
                    Button("Выбрать приложение…", action: choose)
                }
                .fixedSize()
                Button("Удалить", action: remove).disabled(selection.isEmpty)
            }
            if let error = model.settingsError { ErrorText(error) }
        }
        .padding(20)
    }

    /// Running apps with a Dock icon, not excluded yet, by name.
    private func runningApps() -> [(String, String)] {
        NSWorkspace.shared.runningApplications
            .filter { $0.activationPolicy == .regular }
            .compactMap { app in app.bundleIdentifier.map { ($0, app.localizedName ?? $0) } }
            .filter { $0.0 != Bundle.main.bundleIdentifier && !excluded.contains($0.0) }
            .sorted { $0.1.localizedStandardCompare($1.1) == .orderedAscending }
    }

    private func choose() {
        let panel = NSOpenPanel()
        panel.directoryURL = URL(filePath: "/Applications")
        panel.allowedContentTypes = [.application]
        panel.allowsMultipleSelection = true
        guard panel.runModal() == .OK else { return }
        for url in panel.urls {
            if let id = Bundle(url: url)?.bundleIdentifier { add(id) }
        }
    }

    private func add(_ id: String) {
        guard !excluded.contains(id) else { return }
        model.update { $0.excludedApps.append(id) }
    }

    private func remove() {
        model.update { $0.excludedApps.removeAll(where: selection.contains) }
        selection = []
    }

    private func url(_ id: String) -> URL? { NSWorkspace.shared.urlForApplication(withBundleIdentifier: id) }

    private func name(_ id: String) -> String {
        url(id).map { FileManager.default.displayName(atPath: $0.path).replacingOccurrences(of: ".app", with: "") } ?? id
    }

    private func icon(_ id: String) -> NSImage {
        url(id).map { NSWorkspace.shared.icon(forFile: $0.path) } ?? NSImage(systemSymbolName: "app", accessibilityDescription: nil)!
    }
}
