pub const META_DATA_VIEW: &str = r#"
.meta-tabs {
  width: 100%;
  display: flex;             /* barre d'onglets | contenu */
}

/* --- barre verticale --- */
.meta-tab-strip {
  flex: 0 0 auto;
  display: flex;
  flex-direction: row;
  gap: 2px;
  padding-top: 4px;
  background: #2b2b2b;
}

.meta-tab {
  
  // padding: 10px 6px;
  border: 1px solid #444;
  border-right: none;
  background: #333;
  color: #ccc;
  cursor: pointer;
  font: inherit;
  white-space: nowrap;
  font-size: 16px;
}
.meta-tab:hover  { background: #3d3d3d; }
.meta-tab.active { background: #1e1e1e; color: #fff; }

/* --- contenu --- */
.meta-tab-content {
  flex: 1 1 0;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: #1e1e1e;
}

.meta-tab-title {
  flex: 0 0 auto;
  padding: 4px 8px;
  font-weight: bold;
  background: #2b2b2b;
  font-size: 16px;
}

.meta-tab-body {
  flex: 1 1 0;
  min-height: 0;             /* indispensable pour le scroll */
  overflow: auto;            /* scrollbars verticale et horizontale */
  padding: 4px;
}
.prompt-block {
    white-space: pre-wrap;        /* conserve les retours à la ligne ET passe à la ligne si trop long */
    overflow-wrap: anywhere;      /* coupe aussi les longues chaînes sans espace */
    word-break: break-word;
    margin: 0;
    max-width: 100%;
    overflow-x: hidden;
}

.exif-table {
    overflow-x: hidden;
    overflow-y: auto;             /* scroll vertical uniquement */
    min-width: 0;
}

.exif-tab {
    min-width: 0;
    overflow-x: hidden;
}
.copy-panel { margin-top: 0; padding-top: 0; border-top: none; }
.copy-title { font-weight: 600; margin-bottom: 6px; }
.copy-subtitle { margin: 8px 0 4px; color: #b5b5b5; font-size: 12px; }
.copy-small { font-size: 12px; color: #b5b5b5; margin: 4px 0; }

/* Ligne du dossier racine : emoji collés au nom */
.copy-root { display: flex; align-items: center; gap: 2px; }
.copy-root-path {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
}

/* Petits boutons emoji plats */
.copy-emoji-btn {
    flex: 0 0 auto;
    padding: 0 4px;
    border: 1px solid transparent;
    border-radius: 4px;
    background: transparent;
    color: inherit;
    font-size: 13px;
    line-height: 20px;
    cursor: pointer;
}
.copy-emoji-btn:hover { background: #3a3a3a; border-color: #4a4a4a; }
.copy-emoji-btn:disabled { opacity: 0.4; cursor: default; }

/* Sous-dossiers : texte plus petit, vert si une copie existe déjà */
.copy-row { display: flex; align-items: center; gap: 2px; font-size: 12px; }
.copy-name {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 15px;
}
.copy-name-done { color: #6fcf7f; }

.copy-used-row {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: #9fd8a8;
}
.copy-message { margin-top: 8px; word-break: break-word; }

/* Popin */
.copy-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1000;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 0, 0, 0.5);
}
.copy-modal {
    width: min(360px, 90vw);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    background: #2b2b2b;
    border: 1px solid #4a4a4a;
    border-radius: 8px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
}
.copy-modal-title { font-weight: 600; }
.copy-modal-error { margin: 0; color: #ff8a80; font-size: 12px; word-break: break-word; }
.copy-modal-actions { display: flex; justify-content: flex-end; gap: 8px; }
.copy-modal-actions .toolbar-button { border-color: #4a4a4a; }
.copy-modal-actions .copy-primary { border-color: #4cc2ff; }
.copy-new-input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid #4a4a4a;
    border-radius: 4px;
    background: #333;
    color: inherit;
    font: inherit;
}
.copy-new-input:focus { outline: none; border-color: #4cc2ff; }
.copy-hr {
  border: none;
  width: 100%;
  height: 1px;
  background-color: white;
  margin: 0;
}

.gps-map {
    display: block;
    width: 100%;
    height: 240px;
    margin: 8px 0;
    border: 0;
    border-radius: 6px;
}
"#;   