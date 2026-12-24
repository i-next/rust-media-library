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

"#;   