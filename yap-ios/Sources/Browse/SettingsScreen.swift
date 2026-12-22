import SwiftUI

/// Account first (who is signed in, their name, whether their progress is
/// saved), then preferences and about; identifiers and sync internals sit in a
/// collapsed diagnostics section, with account deletion below everything else.
/// Course switching lives on Home.
struct SettingsScreen: View {
    @Environment(AuthStore.self) private var auth
    @Environment(AuthSheet.self) private var authSheet
    @AppStorage("yap-animated-background") private var animatedBackground = true
    let session: YapSession
    @State private var name = ""
    @State private var saving = false
    @State private var syncing = false
    @State private var error: String?
    @State private var confirmingDelete = false
    @State private var deleting = false
    @State private var deleteFailed = false
    @State private var copiedConnectorURL = false
    @FocusState private var editingName: Bool
    var body: some View {
        TimelineView(.every(1)) { context in
            let sync = session.weapon?.sync_status(online: session.online, now_ms: context.date.timeIntervalSince1970 * 1000,
                manual_sync_in_flight: syncing, host_sync_error: session.syncError)
            ScrollView {
                VStack(alignment: .leading, spacing: 24) {
                    if auth.userId != nil {
                        account(sync)
                    } else {
                        CardSection {
                            Button { authSheet.present(tab: .signIn) } label: { RowLabel(account_copy().sign_in_action) }
                        }
                    }
                    CardSection(L("settings-screen-appearance")) {
                        Toggle(L("mode-toggle-animated-background"), isOn: $animatedBackground).tint(.yapSwitchTint).frame(minHeight: 44)
                    }
                    connector()
                    CardSection(L("common-about")) {
                        SettingsRow(sync?.version_label ?? L("settings-screen-version")) { Text(get_app_version()).monospacedDigit() }
                        Divider()
                        Link(destination: URL(string: "https://yap.town/privacy")!) { SettingsRow(L("settings-screen-privacy-policy")) { Image(systemName: "arrow.up.right") } }
                        Divider()
                        Link(destination: URL(string: "https://yap.town/terms")!) { SettingsRow(L("common-terms")) { Image(systemName: "arrow.up.right") } }
                        Divider()
                        NavigationLink { AboutView(initialSection: .credits) } label: { SettingsRow(L("common-credits")) { Image(systemName: "chevron.right") } }
                    }
                    if let sync, let weapon = session.weapon { diagnostics(sync, deviceId: weapon.device_id) }
                    if auth.userId != nil { deleteAccountSection() }
                }.padding(20).frame(maxWidth: .readableColumn).frame(maxWidth: .infinity)
            }
        }
        .background(.clear).navigationTitle(L("common-settings"))
        .onAppear { name = auth.displayName ?? "" }
        .onChange(of: auth.displayName) { old, new in if name == (old ?? "") { name = new ?? "" } }
        #if DEBUG
        .onAppear { DebugHarness.shared.activeScreen = .settings }
        .onChange(of: DebugHarness.shared.commandID) { _, _ in
            guard DebugHarness.shared.activeScreen == .settings else { return }
            if ["sync", "force-push"].contains(DebugHarness.shared.command) { sync() }
            if DebugHarness.shared.command == "delete-account-prompt" { confirmingDelete = true }
            if DebugHarness.shared.command == "status", let state = session.weapon?.get_sync_state(target: .Supabase) { DebugHarness.log("settings finished=\(String(describing: state.last_sync_finished?.date))") }
        }
        #endif
    }

    private func account(_ sync: SyncStatusView?) -> some View {
        let email = auth.session?.user.email ?? ""
        let shown = (auth.displayName?.isEmpty == false ? auth.displayName : nil) ?? email
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        return CardSection(L("settings-screen-account")) {
            HStack(spacing: 12) {
                Text(shown.prefix(1).uppercased())
                    .font(.title3.weight(.semibold)).foregroundStyle(Color.yapOnAccent)
                    .frame(width: 44, height: 44).background(Color.yapAccent, in: Circle())
                VStack(alignment: .leading, spacing: 2) {
                    Text(shown).font(.headline).foregroundStyle(Color.yapText).lineLimit(1)
                    if shown != email { Text(email).font(.subheadline).foregroundStyle(Color.yapMuted).lineLimit(1) }
                }
            }.padding(.vertical, 12)
            Divider()
            HStack(spacing: 12) {
                Text(L("settings-screen-display-name"))
                TextField(L("settings-screen-add-a-name"), text: $name)
                    .multilineTextAlignment(.trailing).foregroundStyle(Color.yapMuted)
                    .focused($editingName).submitLabel(.done)
                    .onSubmit { Task { await save() } }
                    .onChange(of: name) { _, value in name = String(value.prefix(50)) }
                if trimmed != (auth.displayName ?? "") && !trimmed.isEmpty {
                    Button(saving ? L("common-saving-ellipsis") : L("common-save")) { Task { await save() } }
                        .buttonStyle(.borderedProminent).controlSize(.small).foregroundStyle(Color.yapOnAccent).disabled(saving)
                }
            }.frame(minHeight: 44)
            if let error { Text(error).font(.footnote).foregroundStyle(Color.yapNegativeForeground).padding(.bottom, 8) }
            if let sync {
                Divider()
                HStack(spacing: 8) {
                    Image(systemName: syncSymbol(sync)).foregroundStyle(statusColor(sync.severity))
                    Text(syncLine(sync)).foregroundStyle(statusColor(sync.severity))
                    Spacer(minLength: 0)
                }.frame(minHeight: 44)
                if let banner = sync.offline_banner { Text(banner).font(.footnote).foregroundStyle(Color.yapMuted).padding(.bottom, 8) }
                if let error = sync.error { Text(error).font(.footnote).foregroundStyle(Color.yapNegativeForeground).padding(.bottom, 8) }
            }
            Divider()
            Button(role: .destructive) { Task { await auth.signOut() } } label: { RowLabel(L("settings-screen-sign-out")) }
                .disabled(auth.busy || deleting)
            if let error = auth.error { Text(error).font(.footnote).foregroundStyle(Color.yapNegativeForeground).padding(.bottom, 8) }
        }
    }

    private func deleteAccountSection() -> some View {
        let copy = account_copy()
        return CardSection {
            Button(role: .destructive) { confirmingDelete = true } label: { RowLabel(deleting ? copy.deleting_account : copy.delete_account_action) }
                .disabled(auth.busy || deleting)
                .alert(copy.delete_account_title, isPresented: $confirmingDelete) {
                    Button(copy.delete_account_confirm, role: .destructive) { Task { await deleteAccount() } }
                    Button(L("common-cancel"), role: .cancel) {}
                } message: { Text(copy.delete_account_body) }
            if deleteFailed { Text(copy.delete_account_failed).font(.footnote).foregroundStyle(Color.yapNegativeForeground).padding(.bottom, 8) }
        }
    }

    /// How to connect an AI assistant to the account through yap's MCP connector.
    private func connector() -> some View {
        let copy = connector_copy()
        return CardSection(copy.title) {
            Text(copy.body).font(.footnote).foregroundStyle(Color.yapMuted).padding(.vertical, 8)
            Divider()
            HStack(spacing: 12) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(copy.url_label).font(.footnote).foregroundStyle(Color.yapMuted)
                    Text(copy.url).font(.caption.monospaced()).foregroundStyle(Color.yapText).textSelection(.enabled)
                }
                Spacer(minLength: 0)
                Button(copiedConnectorURL ? copy.copied : copy.copy_action) {
                    UIPasteboard.general.string = copy.url
                    copiedConnectorURL = true
                    Task { try? await Task.sleep(for: .seconds(2)); copiedConnectorURL = false }
                }.buttonStyle(.bordered).controlSize(.small)
            }.frame(minHeight: 44)
            Divider()
            VStack(alignment: .leading, spacing: 8) {
                Text(copy.claude_step)
                Text(copy.chatgpt_step)
            }.font(.footnote).foregroundStyle(Color.yapMuted).padding(.vertical, 8)
            Divider()
            Link(destination: URL(string: copy.guide_url)!) { SettingsRow(copy.guide_action) { Image(systemName: "arrow.up.right") } }
        }
    }

    private func diagnostics(_ sync: SyncStatusView, deviceId: String) -> some View {
        CardSection {
            DisclosureGroup {
                VStack(alignment: .leading, spacing: 0) {
                    Text(sync.description).font(.footnote).foregroundStyle(Color.yapMuted).padding(.vertical, 8)
                    SettingsRow(sync.local_events_label) { Text("\(sync.local_events)").monospacedDigit() }
                    SettingsRow(sync.server_events_label) { Text("\(sync.server_events)").monospacedDigit() }
                    if let userId = auth.userId { IdentifierRow(label: sync.user_id_label, value: userId) }
                    IdentifierRow(label: sync.device_id_label, value: deviceId)
                    Button { self.sync() } label: { RowLabel(sync.sync_button_label) }.disabled(!sync.sync_button_enabled)
                }
            } label: {
                Text(L("settings-screen-diagnostics")).foregroundStyle(Color.yapText).frame(minHeight: 44)
            }
        }
    }

    private func syncLine(_ sync: SyncStatusView) -> String {
        guard sync.status != .Offline, let finished = sync.last_sync_finished_ms else { return sync.label }
        return "\(sync.label) · \(Date(timeIntervalSince1970: finished / 1000).formatted(date: .omitted, time: .shortened))"
    }
    private func syncSymbol(_ sync: SyncStatusView) -> String {
        if sync.status == .Offline { return "wifi.slash" }
        if sync.running { return "arrow.triangle.2.circlepath" }
        return sync.severity == .Neutral ? "checkmark.icloud" : "exclamationmark.icloud"
    }
    private func statusColor(_ severity: SyncSeverity) -> Color {
        switch severity {
        case .Neutral: .yapMuted
        case .Caution: .yapCautionForeground
        case .Negative: .yapNegativeForeground
        }
    }
    private func sync() {
        guard !syncing else { return }
        syncing = true
        Task {
            await session.syncWithSupabase(forceUpload: true); syncing = false
            #if DEBUG
            DebugHarness.log("manual sync finished=\(String(describing: session.weapon?.get_sync_state(target: .Supabase).last_sync_finished?.date)) error=\(session.syncError ?? "none")")
            #endif
        }
    }
    private func save() async {
        guard !saving, let token = auth.accessToken else { return }
        let value = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !value.isEmpty, value != auth.displayName else { return }
        saving = true; error = nil
        defer { saving = false }
        do {
            _ = try await update_profile(display_name: value, bio: nil, access_token: token)
            auth.displayName = value; auth.needsDisplayName = false; editingName = false
        } catch { self.error = L("settings-screen-couldn-t-save-your-display-name-please-try-again") }
    }
    /// The Weapon deletes the account, wipes its local store and goes inert, so
    /// the sign-out's final flush can't write anything back. Unfinished review
    /// drafts live in UserDefaults, so they go here.
    private func deleteAccount() async {
        guard let weapon = session.weapon, let token = auth.accessToken else { return }
        deleting = true; deleteFailed = false
        do {
            try await weapon.delete_account(access_token: token)
            if let userId = auth.userId {
                let defaults = UserDefaults.standard
                for key in defaults.dictionaryRepresentation().keys where is_pending_review_key_for_user(key: key, user_id: userId) {
                    defaults.removeObject(forKey: key)
                }
            }
            await auth.signOut()
        } catch {
            Telemetry.breadcrumb("account", "Account deletion failed: \(error)", failed: true)
            deleteFailed = true
        }
        deleting = false
    }
}

private struct SettingsRow<Trailing: View>: View {
    let title: String
    @ViewBuilder var trailing: Trailing
    init(_ title: String, @ViewBuilder trailing: () -> Trailing) {
        self.title = title; self.trailing = trailing()
    }
    var body: some View {
        HStack(spacing: 12) {
            Text(title).foregroundStyle(Color.yapText)
            Spacer(minLength: 0)
            trailing.foregroundStyle(Color.yapMuted)
        }.frame(minHeight: 44)
    }
}

/// A button's label spanning its row, so the whole row takes the tap.
private struct RowLabel: View {
    let title: String
    init(_ title: String) { self.title = title }
    var body: some View {
        Text(title).frame(maxWidth: .infinity, minHeight: 44, alignment: .leading).contentShape(Rectangle())
    }
}

private struct IdentifierRow: View {
    let label: String
    let value: String
    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(label).font(.footnote).foregroundStyle(Color.yapMuted)
            Text(value).font(.caption.monospaced()).foregroundStyle(Color.yapText).textSelection(.enabled)
        }.padding(.vertical, 6)
    }
}
