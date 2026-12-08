import AppKit
import SwiftUI
import UniformTypeIdentifiers

extension DataKind {
    static let all: [DataKind] = [.exceptions, .autoreplace, .learned]

    var title: String {
        switch self {
        case .exceptions: "Исключения"
        case .autoreplace: "Автозамена"
        case .learned: "Выученное"
        }
    }

    var format: String {
        switch self {
        case .exceptions: "TXT, UTF-8: одно слово на строку, строки с # пропускаются."
        case .autoreplace: "CSV: from,to"
        case .learned: "CSV: word,lang,count"
        }
    }

    var fileName: String {
        switch self {
        case .exceptions: "exceptions.txt"
        case .autoreplace: "autoreplace.csv"
        case .learned: "learned.csv"
        }
    }

    var types: [UTType] { self == .exceptions ? [.plainText] : [.commaSeparatedText, .plainText] }
}

/// A replace import waiting for confirmation.
private struct Replace {
    let kind: DataKind
    let url: URL
}

struct ImportExportView: View {
    @Environment(AppModel.self) private var model
    @State private var pending: (kind: DataKind, mode: ImportMode)?
    @State private var picking = false
    @State private var replace: Replace?
    @State private var confirming = false
    @State private var result: (kind: DataKind, report: ImportReport)?
    @State private var saved: String?
    @State private var error: String?

    var body: some View {
        Form {
            ForEach(DataKind.all, id: \.self) { kind in
                Section(kind.title) {
                    Text(kind.format).foregroundStyle(.secondary)
                    HStack {
                        Button("Добавить из файла…") { pick(kind, .merge) }
                        Button("Заменить из файла…") { pick(kind, .replace) }
                        Spacer()
                        Button("Экспорт…") { export(kind) }
                    }
                }
            }
            if let result { report(result.kind, result.report) }
            if let saved { Section { Label(saved, systemImage: "checkmark.circle") } }
            if let error { Section { ErrorText(error) } }
        }
        .formStyle(.grouped)
        .fileImporter(isPresented: $picking, allowedContentTypes: pending?.kind.types ?? [.plainText]) { r in
            guard let pending else { return }
            switch r {
            case .failure(let e):
                error = "Не удалось открыть файл: \(e.localizedDescription)"
            case .success(let url) where pending.mode == .replace:
                // Next runloop turn: the dialog is not shown while the open panel is still closing.
                Task {
                    replace = Replace(kind: pending.kind, url: url)
                    confirming = true
                }
            case .success(let url):
                run(pending.kind, .merge, url)
            }
        }
        .confirmationDialog(
            "Заменить список «\(replace?.kind.title ?? "")»?",
            // A plain @State flag: Binding(get:set:) over Bool crashes the Swift 6.3 compiler.
            isPresented: $confirming,
            presenting: replace
        ) { r in
            Button("Заменить", role: .destructive) { run(r.kind, .replace, r.url) }
        } message: { r in
            Text("Текущий список будет полностью заменён содержимым файла «\(r.url.lastPathComponent)». Отменить это нельзя.")
        }
    }

    private func pick(_ kind: DataKind, _ mode: ImportMode) {
        pending = (kind, mode)
        picking = true
    }

    private func run(_ kind: DataKind, _ mode: ImportMode, _ url: URL) {
        saved = nil
        result = nil
        error = failure { result = (kind, try model.core.importFile(kind: kind, path: url.path, mode: mode)) }
    }

    private func export(_ kind: DataKind) {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = kind.fileName
        panel.allowedContentTypes = kind.types
        guard panel.runModal() == .OK, let url = panel.url else { return }
        result = nil
        error = failure { try model.core.exportFile(kind: kind, path: url.path) }
        saved = error == nil ? "Сохранено: \(url.lastPathComponent)" : nil
    }

    private func report(_ kind: DataKind, _ r: ImportReport) -> some View {
        Section("Импорт: \(kind.title)") {
            LabeledContent("Добавлено", value: "\(r.added)")
            LabeledContent("Дубликаты", value: "\(r.duplicates)")
            LabeledContent("Ошибки", value: "\(r.errors.count)")
            ForEach(Array(r.errors.prefix(20).enumerated()), id: \.offset) { _, e in
                Text(e.line == 0 ? "Отклонено: \(e.message)" : "Строка \(e.line): \(e.message)")
                    .foregroundStyle(.secondary)
            }
            if r.errors.count > 20 {
                Text("И ещё \(r.errors.count - 20).").foregroundStyle(.secondary)
            }
        }
    }
}
