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

struct ImportExportView: View {
    @Environment(AppModel.self) private var model
    @State private var pending: (kind: DataKind, mode: ImportMode)?
    @State private var picking = false
    @State private var replaceFile: URL?
    @State private var result: (kind: DataKind, report: ImportReport)?
    @State private var saved: String?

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
            if let error = model.error { Section { ErrorText(error) } }
        }
        .formStyle(.grouped)
        .fileImporter(isPresented: $picking, allowedContentTypes: pending?.kind.types ?? [.plainText]) { r in
            guard let url = try? r.get(), let pending else { return }
            if pending.mode == .replace { replaceFile = url } else { run(url) }
        }
        .confirmationDialog(
            "Заменить список «\(pending?.kind.title ?? "")»?",
            isPresented: Binding(get: { replaceFile != nil }, set: { if !$0 { replaceFile = nil } })
        ) {
            Button("Заменить", role: .destructive) {
                if let replaceFile { run(replaceFile) }
            }
        } message: {
            Text("Текущий список будет полностью заменён содержимым файла «\(replaceFile?.lastPathComponent ?? "")». Отменить это нельзя.")
        }
    }

    private func pick(_ kind: DataKind, _ mode: ImportMode) {
        pending = (kind, mode)
        picking = true
    }

    private func run(_ url: URL) {
        guard let pending else { return }
        saved = nil
        result = nil
        model.attempt {
            result = (pending.kind, try model.core.importFile(kind: pending.kind, path: url.path, mode: pending.mode))
        }
    }

    private func export(_ kind: DataKind) {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = kind.fileName
        panel.allowedContentTypes = kind.types
        guard panel.runModal() == .OK, let url = panel.url else { return }
        result = nil
        if model.attempt({ try model.core.exportFile(kind: kind, path: url.path) }) {
            saved = "Сохранено: \(url.lastPathComponent)"
        }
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
