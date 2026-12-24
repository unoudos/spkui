# THIS FILE IS AUTO-GENERATED. DO NOT MODIFY!!

# Copyright 2020-2023 Tauri Programme within The Commons Conservancy
# SPDX-License-Identifier: Apache-2.0
# SPDX-License-Identifier: MIT

-keep class dev.spork.movil.* {
  native <methods>;
}

-keep class dev.spork.movil.WryActivity {
  public <init>(...);

  void setWebView(dev.spork.movil.RustWebView);
  java.lang.Class getAppClass(...);
  int getId();
  java.lang.String getVersion();
  int startActivity(...);
}

-keep class dev.spork.movil.Ipc {
  public <init>(...);

  @android.webkit.JavascriptInterface public <methods>;
}

-keep class dev.spork.movil.RustWebView {
  public <init>(...);

  void loadUrlMainThread(...);
  void loadHTMLMainThread(...);
  void evalScript(...);
}

-keep class dev.spork.movil.RustWebChromeClient,dev.spork.movil.RustWebViewClient {
  public <init>(...);
}
