pub const SIDEBAR_CSS: &str = r#"
.sidebar {

    width:var(--sidebar-width);

    min-width:var(--sidebar-width);

    overflow:auto;

    padding:16px;

    background:#202020;

    border-right:1px solid #333;
}
    .aside-top-panel {
  flex: 0 0 250px;
  min-height: 0;
  overflow: hidden;          /* le scroll se fait dans .tab-body */
}

.aside-tabs {
  height: 100%;
  display: flex;             /* barre d'onglets | contenu */
}

/* --- barre verticale --- */
.tab-strip {
  flex: 0 0 auto;
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding-top: 4px;
  background: #2b2b2b;
}

.tab {
  writing-mode: vertical-rl;
  transform: rotate(180deg); /* texte lisible de bas en haut */
  // padding: 10px 6px;
  border: 1px solid #444;
  border-right: none;
  background: #333;
  color: #ccc;
  cursor: pointer;
  font: inherit;
  white-space: nowrap;
  font-size: 12px;
}
.tab:hover  { background: #3d3d3d; }
.tab.active { background: #1e1e1e; color: #fff; }

/* --- contenu --- */
.tab-content {
  flex: 1 1 0;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: #1e1e1e;
}

.tab-title {
  flex: 0 0 auto;
  padding: 4px 8px;
  font-weight: bold;
  background: #2b2b2b;
  font-size: 12px;
}

.tab-body {
  flex: 1 1 0;
  min-height: 0;             /* indispensable pour le scroll */
  overflow: auto;            /* scrollbars verticale et horizontale */
  padding: 4px;
}

input[type="checkbox"].small {
  transform: scale(0.75);
  margin: 4px; /* prevent overlap after scaling */
}

"#;