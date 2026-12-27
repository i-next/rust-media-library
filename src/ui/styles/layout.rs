pub const LAYOUT_CSS: &str = r#"

.app-layout {
    display:flex;
    height:100vh;
    background:var(--bg-main);
    color:var(--text-main);
}

*, *::before, *::after {
  box-sizing: border-box;
}

html, body, #main {
  background:var(--bg-main);
  color:var(--text-main);
  height: 100%;
  margin: 0;
  padding: 0;
  overflow: hidden;       /* aucune scrollbar au niveau de la fenêtre */
}

.main-panel {
  height: 100%;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.top-panel {
  flex: 1 1 0;
  min-height: 0;          /* indispensable pour que le scroll interne fonctionne */
  display: flex;
}

.aside-top-panel {
  flex: 0 0 250px;
  overflow-y: auto;       /* optionnel */
}

.main-top-panel {
  flex: 1 1 0;
  min-width: 0;
  min-height: 0;
  overflow-y: auto;       /* la seule scrollbar */
}

.bottom-panel {
  flex: 0 0 auto;
  max-height: 80%;
  overflow-y: auto;
}

.panel-title {
    padding-left:12px;
    color:#eee;
    margin-top:12px;
}

.bottom-panel {
  flex: 0 0 auto;          /* la hauteur vient maintenant du style inline */
  max-height: 80%;         /* évite de manger tout le top-panel */
  overflow-y: auto;
}

.splitter {
  position: relative;
  flex: 0 0 auto;
  height: 2px;
  background: #444;
  cursor: row-resize;
}

.splitter::before {
  content: "";
  position: absolute;
  left: 0;
  right: 0;
  top: -4px;
  bottom: -4px;             /* zone de saisie de ~10px, invisible */
}

.splitter:hover,
.main-panel.dragging .splitter {
  background: #888;
}

/* pendant le drag : pas de sélection de texte, curseur constant */
.main-panel.dragging {
  user-select: none;
  cursor: row-resize;
}

.header-panel {
  flex: 0 0 50px;          /* hauteur fixe de 50px, ne rétrécit pas */
  overflow: hidden;
}
  
@media (min-width:3000px) {

    :root {

        --sidebar-width:300px;
        --details-width:420px;
        --thumb-size: 260px;

        --font-size: 16px;
    }
}



h1{
    margin-right: 10px;
}
.viewer-backdrop {
    position: fixed;
    inset: 0;
    z-index: 2100;
    display: flex;
    flex-direction: column;
    background: rgba(0, 0, 0, 0.94);
    outline: none;
    color: #e6e6e6;
}
.viewer-top {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 8px 14px;
    background: rgba(0, 0, 0, 0.5);
}
.viewer-title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}
.viewer-count { color: #b5b5b5; font-size: 12px; }
.viewer-tools { display: flex; gap: 4px; }
.viewer-btn {
    padding: 4px 8px;
    border: 1px solid transparent;
    border-radius: 4px;
    background: transparent;
    color: inherit;
    font-size: 15px;
    cursor: pointer;
}
.viewer-btn:hover { background: #3a3a3a; border-color: #4a4a4a; }
.viewer-stage {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
}
.viewer-img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    user-select: none;
    transform-origin: center;
}
.viewer-preload { display: none; }
.viewer-nav {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    width: 44px;
    height: 72px;
    border: none;
    border-radius: 6px;
    background: rgba(0, 0, 0, 0.4);
    color: #fff;
    font-size: 34px;
    cursor: pointer;
}
.viewer-nav:hover { background: rgba(60, 60, 60, 0.8); }
.viewer-prev { left: 12px; }
.viewer-next { right: 12px; }
"#;