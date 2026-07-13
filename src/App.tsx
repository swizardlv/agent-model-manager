import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { 
  Play, 
  Square, 
  RefreshCw, 
  ShieldAlert, 
  Star, 
  Trash2, 
  Plus, 
  Activity,  
  AlertTriangle,
  Settings,
  Sun,
  Moon,
  Globe2,
  Terminal,
  Layers,
  Info,
  ChevronDown,
  ChevronRight,
  Edit3
} from "lucide-react";
import "./App.css";

const BrandLogo = ({ size = 24, className = "" }: { size?: number; className?: string }) => (
  <svg 
    viewBox="0 0 100 100" 
    width={size} 
    height={size} 
    className={className}
    style={{ fill: "currentColor", flexShrink: 0 }}
  >
    <g>
      <path d="M 24 72 Q 42 66, 48 48 T 76 28" fill="none" stroke="currentColor" strokeWidth="5.5" strokeLinecap="round" />
      <path d="M 24 72 Q 18 42, 38 34" fill="none" stroke="currentColor" strokeWidth="2.2" opacity="0.35" strokeLinecap="round" />
      <path d="M 38 34 Q 48 48, 76 28" fill="none" stroke="currentColor" strokeWidth="2.2" opacity="0.35" strokeLinecap="round" />
      
      <circle cx="24" cy="72" r="11" fill="currentColor" />
      <circle cx="48" cy="48" r="13" fill="currentColor" />
      <circle cx="76" cy="28" r="9" fill="currentColor" />
      
      <circle cx="38" cy="34" r="5" fill="currentColor" opacity="0.5" />
      <circle cx="64" cy="58" r="3.5" fill="currentColor" opacity="0.3" />
    </g>
  </svg>
);

// Rust 端接口对应的数据结构
interface ModelConfigObject {
  id: string;
  name?: string;
  contextWindow?: number;
  maxTokens?: number;
  extra?: Record<string, any>;
}

interface ProviderConfig {
  apiKey?: string;
  baseUrl?: string;
  models: ModelConfigObject[];
}

interface ModelSelection {
  primary?: string;
  fallbacks: string[];
}

interface AgentDefaults {
  workspace?: string;
  model: ModelSelection;
}

interface AgentsConfig {
  defaults: AgentDefaults;
}

interface ModelsConfig {
  mode?: string;
  providers: Record<string, ProviderConfig>;
}

interface GatewayConfig {
  mode?: string;
  port?: number;
}

interface OpenClawConfig {
  schema?: string;
  gateway?: GatewayConfig;
  agents: AgentsConfig;
  models: ModelsConfig;
}

interface ManagerMetadata {
  disabled_models: string[];
  disabled_providers: string[];
  active_agent?: string;
  custom_binary_path?: string;
}

interface ProviderInfo {
  id: String;
  name: String;
  default_models: string[];
}

interface LatencyState {
  status: "idle" | "loading" | "success" | "error";
  latency?: number;
  errorMsg?: string;
}

// 常见官方 Provider 的默认 API 地址映射
const OFFICIAL_BASE_URLS: Record<string, string> = {
  openai: "https://api.openai.com/v1",
  anthropic: "https://api.anthropic.com",
  google: "https://generativelanguage.googleapis.com",
  deepseek: "https://api.deepseek.com/v1",
  openrouter: "https://openrouter.ai/api/v1",
  groq: "https://api.groq.com/openai/v1",
  together: "https://api.together.xyz/v1",
  mistral: "https://api.mistral.ai/v1",
  minimax: "https://api.minimaxi.chat/v1",
  "minimax-cn": "https://api.minimax.chat/v1"
};

// Ctx 可选的预设列表
const CTX_OPTIONS = [
  { label: "32k", value: 32768 },
  { label: "64k", value: 65536 },
  { label: "128k", value: 131072 },
  { label: "256k", value: 262144 },
  { label: "512k", value: 524288 },
  { label: "1M", value: 1048576 }
];

// 寻找最接近的预设 Ctx 参数数值
const findClosestCtxValue = (val?: number): number => {
  if (!val) return 131072; // 默认使用 128k
  return CTX_OPTIONS.reduce((prev, curr) => {
    return Math.abs(curr.value - val) < Math.abs(prev.value - val) ? curr : prev;
  }).value;
};

// 多语言翻译包
const translations = {
  zh: {
    title: "Agent 模型管理器",
    tag: "多 Agent 配置面板",
    daemonMgmt: "守护进程管理",
    activeModels: "活动模型配置",
    officialCatalog: "官方渠道导入",
    customEndpoint: "自定义 Endpoint",
    subFetch: "订阅链接导入",
    executablePath: "可执行文件路径",
    startGateway: "启动 Gateway",
    stopGateway: "停止 Gateway",
    hotRestart: "热重启 Agent",
    notice: "注意事项",
    noticeText: "配置变更时，请执行热重启使配置修改立即生效。",
    addModel: "新增模型",
    emptyModels: "当前没有配置任何活动模型",
    emptyModelsSub: "您可以点击下方按钮快速从官方目录导入，或添加自定义/订阅模型。",
    testing: "测速中...",
    fail: "失败",
    test: "测试",
    setDefault: "设为 Primary",
    globalDefault: "Primary",
    customSubUrl: "订阅 URL",
    parseImport: "拉取并选择模型",
    gatewayRunning: "Gateway 运行中",
    gatewayStopped: "Gateway 已停止",
    // 弹窗
    addModelTitle: "新增模型配置",
    providerId: "Provider ID *",
    apiKey: "API Key (选填)",
    apiKeyReq: "API Key (必填)",
    baseUrl: "Base URL (选填)",
    baseUrlReq: "Base URL (必填)",
    fetchModelsBtn: "拉取可用模型",
    fetchLoading: "拉取中...",
    selectAll: "全选",
    deselectAll: "取消全选",
    cancel: "取消",
    confirmAdd: "确认添加",
    noModelsFetched: "当前暂无拉取列表。请输入 Base URL 后点击拉取。",
    agentLabel: "当前 Agent",
    underDev: "建设中",
    underDevDesc: "该 Agent 的模型与守护进程配置管理模块仍处于开发阶段，敬请期待！",
    gatewayLogs: "网关运行日志",
    clearLogs: "清空日志",
    selectProvider: "选择官方 Provider",
    pathErrorText: "默认找不到 openclaw 守护程序。请指定正确的执行路径。",
    // 参数设置与进程状态
    contextWindow: "上下文窗口 (Context Window)",
    maxTokens: "最大 Tokens (Max Tokens)",
    paramsModified: "参数修改已保存！请点击左侧「热重启 Agent」重新加载配置。",
    daemonStatus: "运行状态",
    daemonRunning: "运行中",
    daemonStopped: "已停止",
    pathwayGuide: "未在系统 PATH 中找到默认的 openclaw 守护进程。为使状态检测和日志监控能正常工作，请在下方输入其正确的绝对可执行文件路径，并重新点击启动。",
    sysLogsWarn: "[日志监控] 日志捕获仅适用于由此客户端通过“启动 Gateway”按钮拉起的子进程。如果是从外部独立终端运行的实例，请先在外部将其停止，并使用左侧“启动 Gateway”来重新拉起进程。",
    contextLengthLabel: "上下文长度(Ctx)",
    maxTokensLabel: "最大Tokens(Max Tok)",
  },
  en: {
    title: "Agent Model Manager",
    tag: "Multi-Agent Dashboard",
    daemonMgmt: "Daemon Management",
    activeModels: "Active Models",
    officialCatalog: "Official Channels",
    customEndpoint: "Custom Endpoint",
    subFetch: "Subscription Import",
    executablePath: "Executable Path",
    startGateway: "Start Gateway",
    stopGateway: "Stop Gateway",
    hotRestart: "Hot-Restart Agent",
    notice: "Notice",
    noticeText: "Perform Hot-Restart on config changes to apply modifications immediately.",
    addModel: "Add Model",
    emptyModels: "No active models configured",
    emptyModelsSub: "You can import models from the official catalog or add custom/subscription ones.",
    testing: "Testing...",
    fail: "Fail",
    test: "Test",
    setDefault: "Set Primary",
    globalDefault: "Primary",
    customSubUrl: "Subscription URL",
    parseImport: "Fetch & Select Models",
    gatewayRunning: "Gateway Running",
    gatewayStopped: "Gateway Stopped",
    // Modals
    addModelTitle: "Add Model Config",
    providerId: "Provider ID *",
    apiKey: "API Key (Optional)",
    apiKeyReq: "API Key (Required)",
    baseUrl: "Base URL (Optional)",
    baseUrlReq: "Base URL (Required)",
    fetchModelsBtn: "Fetch Available Models",
    fetchLoading: "Fetching...",
    selectAll: "Select All",
    deselectAll: "Deselect All",
    cancel: "Cancel",
    confirmAdd: "Confirm Add",
    noModelsFetched: "No models fetched. Please enter Base URL and click Fetch.",
    agentLabel: "Current Agent",
    underDev: "Under Dev",
    underDevDesc: "The configuration and runtime management for this Agent is currently under construction.",
    gatewayLogs: "Gateway Runtime Logs",
    clearLogs: "Clear Logs",
    selectProvider: "Select Official Provider",
    pathErrorText: "openclaw daemon not found by default. Please specify the executable path.",
    // Parameters and Daemon Status
    contextWindow: "Context Window",
    maxTokens: "Max Tokens",
    paramsModified: "Model parameters saved! Click 'Hot-Restart Agent' to apply configuration changes.",
    daemonStatus: "Daemon Status",
    daemonRunning: "Running",
    daemonStopped: "Stopped",
    pathwayGuide: "Default openclaw daemon not found in PATH. To enable process monitoring and log capture, please specify the absolute path below and click 'Start Gateway'.",
    sysLogsWarn: "[Logs Monitor] Output capture is only available for processes launched via 'Start Gateway' in this client. If it was started from an external shell, please stop it externally and launch it here instead.",
    contextLengthLabel: "Context Length(Ctx)",
    maxTokensLabel: "Max Tokens(Max Tok)",
  }
};

function App() {
  // App Config & Meta State
  const [config, setConfig] = useState<OpenClawConfig>({
    gateway: { mode: "local", port: 18789 },
    agents: { defaults: { model: { fallbacks: [] } } },
    models: { providers: {} }
  });
  const [metadata, setMetadata] = useState<ManagerMetadata>({
    disabled_models: [],
    disabled_providers: []
  });

  // App UI State
  const [isRunning, setIsRunning] = useState(false);
  const [binaryPath, setBinaryPath] = useState("openclaw");
  const [binaryPathNotFound, setBinaryPathNotFound] = useState(false);
  const [latencyMap, setLatencyMap] = useState<Record<string, LatencyState>>({});
  const [logsList, setLogsList] = useState<string[]>([]);
  
  // Theme & Language State
  const [theme, setTheme] = useState<"light" | "dark">("dark");
  const [appVersion, setAppVersion] = useState("");
  const [lang, setLang] = useState<"zh" | "en">("zh");
  const t = translations[lang];

  // Global Agent Navigation State (OpenClaw, Hermes, Pi)
  const [currentAgent, setCurrentAgent] = useState<"openclaw" | "hermes" | "pi">("openclaw");

  const handleAgentSwitch = async (agent: "openclaw" | "hermes") => {
    try {
      await invoke("switch_agent_cmd", { agentType: agent });
      setCurrentAgent(agent);
      await loadConfig();
    } catch (err) {
      alert(`${lang === "zh" ? "切换 Agent 失败" : "Failed to switch Agent"}: ${err}`);
    }
  };

  // Scraper cache (Providers List)
  const [providersList, setProvidersList] = useState<ProviderInfo[]>([]);

  // Accordion Expand/Collapse state for active model providers grouping
  const [collapsedProviders, setCollapsedProviders] = useState<Record<string, boolean>>({});

  // -------------------------------------------------------------
  // Unified "Add Model" Modal State
  // -------------------------------------------------------------
  const [deleteConfirmTarget, setDeleteConfirmTarget] = useState<{ providerId: string; modelId: string } | null>(null);
  const [isAddingModel, setIsAddingModel] = useState(false);
  const [modalTab, setModalTab] = useState<"library" | "custom">("library");

  // Tab 1: Official Library Selection
  const [selectedLibProvider, setSelectedLibProvider] = useState<ProviderInfo | null>(null);
  const [libApiKey, setLibApiKey] = useState("");
  const [fetchedLibModels, setFetchedLibModels] = useState<string[]>([]);
  const [selectedLibModels, setSelectedLibModels] = useState<string[]>([]);
  const [isFetchingLib, setIsFetchingLib] = useState(false);
  const [extraModelsText, setExtraModelsText] = useState("");

  // 快捷拉取/同步已有 Provider 模型的状态
  const [pullingProviderId, setPullingProviderId] = useState<string | null>(null);
  const [pullingApiKey, setPullingApiKey] = useState("");
  const [pullingBaseUrl, setPullingBaseUrl] = useState("");
  const [fetchedPullModels, setFetchedPullModels] = useState<string[]>([]);
  const [selectedPullModels, setSelectedPullModels] = useState<string[]>([]);
  const [isPulling, setIsPulling] = useState(false);
  const [filterQuery, setFilterQuery] = useState("");

  // Tab 2: Custom Endpoint Selection
  const [customProviderId, setCustomProviderId] = useState("");
  const [customApiKey, setCustomApiKey] = useState("");
  const [customBaseUrl, setCustomBaseUrl] = useState("");
  const [customApiType, setCustomApiType] = useState("openai-completions");
  const [fetchedCustomModels, setFetchedCustomModels] = useState<string[]>([]);
  const [selectedCustomModels, setSelectedCustomModels] = useState<string[]>([]);
  const [isFetchingCustom, setIsFetchingCustom] = useState(false);

  // Updater States
  const [updateInfo, setUpdateInfo] = useState<any>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [showUpdateModal, setShowUpdateModal] = useState(false);

  // Scroll Ref for terminal logs
  const terminalEndRef = useRef<HTMLDivElement>(null);

  // Load configuration, scraper info and settings on start
  useEffect(() => {
    handleCheckUpdate(true);
    loadConfig();
    fetchProviders();
    checkProcessStatus();
    // 从 tauri.conf.json 动态读取版本号，tauri.conf.json 是唯一来源
    getVersion().then(v => setAppVersion(v)).catch(() => setAppVersion("2.3.0"));

    // Check system stored preferences
    const savedTheme = localStorage.getItem("theme") as "light" | "dark" | null;
    const savedLang = localStorage.getItem("lang") as "zh" | "en" | null;
    if (savedTheme) {
      setTheme(savedTheme);
      document.documentElement.setAttribute("data-theme", savedTheme);
    } else {
      document.documentElement.setAttribute("data-theme", "dark");
    }
    if (savedLang) {
      setLang(savedLang);
    }

    // Set intervals for process check and logs fetching
    const processInterval = setInterval(checkProcessStatus, 3000);
    const logsInterval = setInterval(fetchLogs, 1500);

    return () => {
      clearInterval(processInterval);
      clearInterval(logsInterval);
    };
  }, []);

  // Auto scroll terminal to bottom on new log line
  useEffect(() => {
    if (terminalEndRef.current) {
      terminalEndRef.current.scrollIntoView({ behavior: "smooth" });
    }
  }, [logsList]);

  // 当选中的官方 Provider 发生改变时，自动去拉取并预填已存的或系统默认的 API Key
  useEffect(() => {
    if (selectedLibProvider) {
      const updateApiKey = async () => {
        const providerId = String(selectedLibProvider.id);
        let apiKey = config.models.providers[providerId]?.apiKey || "";
        if (!apiKey) {
          try {
            const envKey: string | null = await invoke("get_provider_default_key_cmd", { providerId });
            if (envKey) {
              apiKey = envKey;
            }
          } catch (e) {
            console.error("Failed to load default API key from environment:", e);
          }
        }
        setLibApiKey(apiKey);
      };
      updateApiKey();
    }
  }, [selectedLibProvider, config.models.providers]);

  const loadConfig = async () => {
    try {
      const [clawConfig, meta]: [OpenClawConfig, ManagerMetadata] = await invoke("get_config");
      setConfig(clawConfig);
      setMetadata(meta);

      if (meta && meta.active_agent) {
        const active = meta.active_agent.toLowerCase();
        if (active === "hermes" || active === "openclaw") {
          setCurrentAgent(active as "openclaw" | "hermes");
        }
      }
      
      let initialPath = "openclaw";
      if (meta && typeof meta === "object" && meta.custom_binary_path) {
        initialPath = meta.custom_binary_path;
        setBinaryPath(initialPath);
      }

      // 自愈性验证：启动时立刻探测该二进制文件在系统中是否有效
      try {
        const isPathValid: boolean = await invoke("validate_binary_path_cmd", { 
          path: initialPath 
        });
        setBinaryPathNotFound(!isPathValid);
      } catch (validateErr) {
        console.error("Path validation failed on boot:", validateErr);
        setBinaryPathNotFound(true);
      }
    } catch (err) {
      console.error("Failed to load config:", err);
    }
  };

  const fetchProviders = async () => {
    try {
      const list: ProviderInfo[] = await invoke("fetch_providers_cmd");
      setProvidersList(list);
      if (list.length > 0) {
        const defaultProv = list[0];
        setSelectedLibProvider(defaultProv);
        const models = defaultProv.default_models || [];
        setFetchedLibModels(models);
        setSelectedLibModels(models);
      }
    } catch (err) {
      console.error("Failed to fetch providers:", err);
    }
  };

  const checkProcessStatus = async () => {
    try {
      const running: boolean = await invoke("check_process_running_cmd");
      setIsRunning(running);
    } catch (err) {
      console.error("Failed to check process status:", err);
    }
  };

  const fetchLogs = async () => {
    try {
      const logs: string[] = await invoke("get_gateway_logs");
      setLogsList(logs);
    } catch (err) {
      console.error("Failed to fetch logs:", err);
    }
  };

  // Toggle Theme
  const toggleTheme = () => {
    const nextTheme = theme === "dark" ? "light" : "dark";
    setTheme(nextTheme);
    localStorage.setItem("theme", nextTheme);
    document.documentElement.setAttribute("data-theme", nextTheme);
  };

  // Toggle Language
  const toggleLang = () => {
    const nextLang = lang === "zh" ? "en" : "zh";
    setLang(nextLang);
    localStorage.setItem("lang", nextLang);
  };

  const handleCheckUpdate = async (silent = false) => {
    setCheckingUpdate(true);
    try {
      const info: any = await invoke("check_for_update_cmd");
      setUpdateInfo(info);
      if (info.has_update) {
        setShowUpdateModal(true);
      } else if (!silent) {
        alert(lang === "zh" ? "当前已是最新版本！" : "You are already on the latest version!");
      }
    } catch (err) {
      if (!silent) {
        alert(`${lang === "zh" ? "检测更新失败" : "Failed to check update"}: ${err}`);
      }
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleInstallUpdate = async () => {
    if (!updateInfo) return;
    if (!updateInfo.download_url) {
      try {
        await openUrl(`https://github.com/swizardlv/agent-model-manager/releases/tag/v${updateInfo.latest_version}`);
        setShowUpdateModal(false);
      } catch (err) {
        alert(lang === "zh" ? `打开链接失败: ${err}` : `Failed to open link: ${err}`);
      }
      return;
    }
    setInstallingUpdate(true);
    try {
      await invoke("install_update_cmd", { downloadUrl: updateInfo.download_url });
    } catch (err) {
      alert(`${lang === "zh" ? "升级失败" : "Update failed"}: ${err}`);
      setInstallingUpdate(false);
    }
  };

  // Daemon Process Control
  const handleStartProcess = async () => {
    setBinaryPathNotFound(false);
    try {
      await invoke("start_process_cmd", { binaryPath });
      setIsRunning(true);
      
      const updatedMeta = { ...metadata, custom_binary_path: binaryPath };
      await invoke("save_config", { config, metadata: updatedMeta });
      setMetadata(updatedMeta);
    } catch (err) {
      const errMsg = String(err);
      if (errMsg.includes("未在系统中找到") || errMsg.includes("NotFound")) {
        setBinaryPathNotFound(true);
      }
      alert(`${lang === "zh" ? "启动 Gateway 失败" : "Failed to start Gateway"}: ${err}`);
    }
  };

  const handleStopProcess = async () => {
    try {
      await invoke("stop_process_cmd");
      setIsRunning(false);
    } catch (err) {
      alert(`${lang === "zh" ? "停止 Gateway 失败" : "Failed to stop Gateway"}: ${err}`);
    }
  };

  const handleHotRestart = async () => {
    try {
      setLogsList([`[SYSTEM] ${lang === "zh" ? "已成功发送重启网关服务命令。正在重新挂载日志流..." : "Restart command sent. Reconnecting logs stream..."}`]);
      // 将前端当前的二进制路径作为参数安全传给后端，确保热重启以当前手填的绝对路径触发
      await invoke("hot_restart_cmd", { binary_path: binaryPath });
      setIsRunning(true);
    } catch (err) {
      alert(`${lang === "zh" ? "热重启失败" : "Failed to hot restart"}: ${err}`);
    }
  };

  // Latency checker
  const validateModel = async (providerId: string, modelId: string) => {
    const modelKey = `${providerId}/${modelId}`;
    setLatencyMap(prev => ({ ...prev, [modelKey]: { status: "loading" } }));

    const providerConfig = config.models.providers[providerId];
    const apiKey = providerConfig?.apiKey || "";
    let baseUrl = providerConfig?.baseUrl || "";
    if (!baseUrl) {
      const mappedUrl = OFFICIAL_BASE_URLS[providerId];
      baseUrl = mappedUrl || "";
    }

    try {
      const latency: number = await invoke("validate_model_cmd", { baseUrl, apiKey, modelId });
      setLatencyMap(prev => ({ 
        ...prev, 
        [modelKey]: { status: "success", latency } 
      }));
    } catch (err) {
      setLatencyMap(prev => ({ 
        ...prev, 
        [modelKey]: { status: "error", errorMsg: String(err) } 
      }));
    }
  };

  const handleDeleteModel = async (providerId: string, modelId: string) => {
    try {
      await invoke("delete_model_cmd", { providerId, modelId });
      await loadConfig();
    } catch (err) {
      alert(`Error: ${err}`);
    }
  };
  const handleToggleModel = async (providerId: string, modelId: string, enabled: boolean) => {
    try {
      await invoke("toggle_model_cmd", { providerId, modelId, enabled });
      await loadConfig();
    } catch (err) {
      alert(`Error: ${err}`);
    }
  };

  const handleSetDefault = async (modelName: string) => {
    try {
      await invoke("set_default_model_cmd", { modelName });
      await loadConfig();
    } catch (err) {
      alert(`Error: ${err}`);
    }
  };

  // Toggle selection checklists
  const toggleLibraryModelSelection = (model: string) => {
    setSelectedLibModels(prev => 
      prev.includes(model) ? prev.filter(m => m !== model) : [...prev, model]
    );
  };

  const toggleCustomModelSelection = (model: string) => {
    setSelectedCustomModels(prev => 
      prev.includes(model) ? prev.filter(m => m !== model) : [...prev, model]
    );
  };


  // -------------------------------------------------------------
  // Add model Tab 1: Library select and fetch
  // -------------------------------------------------------------
  const handleLibProviderClick = (prov: ProviderInfo) => {
    setSelectedLibProvider(prov);
    setExtraModelsText("");
    setFilterQuery("");
    // 清空模型列表，等用户填完 API Key 后手动拉取
    setFetchedLibModels([]);
    setSelectedLibModels([]);
  };

  const handleFetchLibModelsList = async () => {
    if (!selectedLibProvider) return;
    if (!libApiKey.trim()) {
      alert(lang === "zh" ? "请先输入 API Key" : "Please enter API Key first");
      return;
    }
    setIsFetchingLib(true);
    try {
      const providerId = String(selectedLibProvider.id);
      // 优先用官方 base URL，如果没有则提示用户
      let baseUrl = OFFICIAL_BASE_URLS[providerId];
      if (!baseUrl) {
        baseUrl = config.models.providers[providerId]?.baseUrl || "";
      }
      if (!baseUrl) {
        alert(lang === "zh" ? "该 Provider 没有内置 API 地址，请使用『自定义 Endpoint』 Tab" : "No base URL for this provider. Use the Custom Endpoint tab.");
        return;
      }
      // 自动拼接 /models
      const cleanUrl = baseUrl.replace(/\/$/, "");
      const fetchUrl = cleanUrl.endsWith("/models") ? cleanUrl : `${cleanUrl}/models`;
      const list: string[] = await invoke("fetch_custom_endpoint_cmd", {
        url: fetchUrl,
        apiKey: libApiKey.trim()
      });
      setFetchedLibModels(list);
      setSelectedLibModels([]);
    } catch (err) {
      // 拉取失败时降级展示内置默认模型列表
      const fallback = (selectedLibProvider?.default_models || []) as string[];
      if (fallback.length > 0) {
        setFetchedLibModels(fallback);
        setSelectedLibModels([]);
        alert(lang === "zh"
          ? `实时拉取失败，已展示内置默认模型列表。错误: ${err}`
          : `Fetch failed, showing built-in default models. Error: ${err}`);
      } else {
        alert(`${lang === "zh" ? "拉取失败: " : "Fetch failed: "}${err}`);
      }
    } finally {
      setIsFetchingLib(false);
    }
  };

  const handleLibImportSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const extraModels = extraModelsText
      .split(/[,\n]/)
      .map(x => x.trim())
      .filter(x => x.length > 0);
    
    const allModelsToImport = Array.from(new Set([...selectedLibModels, ...extraModels]));
    if (!selectedLibProvider || allModelsToImport.length === 0) {
      alert(lang === "zh" ? "请勾选或输入至少一个模型" : "Please select or input at least one model");
      return;
    }

    try {
      for (const m of allModelsToImport) {
        await invoke("add_model_cmd", {
          providerId: String(selectedLibProvider.id),
          modelId: m,
          apiKey: libApiKey.trim() || null,
          baseUrl: null
        });
      }
      setIsAddingModel(false);
      setFetchedLibModels([]);
      setSelectedLibModels([]);
      setExtraModelsText("");
      await loadConfig();
    } catch (err) {
      alert(`Import error: ${err}`);
    }
  };

  // -------------------------------------------------------------
  // Add model Tab 2: Custom Endpoint fetch
  // -------------------------------------------------------------
  const handleFetchCustomModelsList = async () => {
    if (!customBaseUrl) {
      alert(lang === "zh" ? "请输入 Base URL 后再拉取列表" : "Please enter Base URL before fetching");
      return;
    }
    if (!customApiKey.trim()) {
      alert(lang === "zh" ? "请输入 API Key 后再拉取列表" : "Please enter API Key before fetching");
      return;
    }
    setIsFetchingCustom(true);
    try {
      // 自动拼接 /models 路径，和 existing provider 拉取逻辑保持一致
      let fetchUrl = customBaseUrl.trim().replace(/\/$/, "");
      if (!fetchUrl.endsWith("/models") && !fetchUrl.endsWith("/models/")) {
        fetchUrl = `${fetchUrl}/models`;
      }
      const list: string[] = await invoke("fetch_custom_endpoint_cmd", {
        url: fetchUrl,
        apiKey: customApiKey.trim() || null
      });
      setFetchedCustomModels(list);
      setSelectedCustomModels([]);
    } catch (err) {
      alert(`${lang === "zh" ? "拉取失败，请检查 Endpoint 连通性或 API Key 是否正确: " : "Fetch failed, check endpoint connectivity or API Key: "}${err}`);
    } finally {
      setIsFetchingCustom(false);
    }
  };

  const handleCustomImportSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const extraModels = extraModelsText
      .split(/[,\n]/)
      .map(x => x.trim())
      .filter(x => x.length > 0);
    
    const allModelsToImport = Array.from(new Set([...selectedCustomModels, ...extraModels]));
    if (!customProviderId || allModelsToImport.length === 0) {
      alert(lang === "zh" ? "请输入 Provider ID 并选择或手填至少一个模型" : "Provider ID and selected models required");
      return;
    }

    try {
      for (const m of allModelsToImport) {
        await invoke("add_model_cmd", {
          providerId: customProviderId.trim(),
          modelId: m.trim(),
          apiKey: customApiKey.trim() || null,
          baseUrl: customBaseUrl.trim() || null,
          api: customApiType
        });
      }
      setIsAddingModel(false);
      setCustomProviderId("");
      setCustomApiKey("");
      setCustomBaseUrl("");
      setCustomApiType("openai-completions");
      setFetchedCustomModels([]);
      setSelectedCustomModels([]);
      setExtraModelsText("");
      await loadConfig();
    } catch (err) {
      alert(`Custom import error: ${err}`);
    }
  };

  // -------------------------------------------------------------
  // Sync/Pull models for existing provider (Unified Edit Modal)
  // -------------------------------------------------------------
  const handlePullModelsForExistingProvider = async (providerId: string) => {
    setPullingProviderId(providerId);
    
    const provConfig = config.models.providers[providerId];
    let apiKey = provConfig?.apiKey || "";
    let baseUrl = provConfig?.baseUrl || OFFICIAL_BASE_URLS[providerId] || "";
    
    if (!apiKey) {
      try {
        const envKey: string | null = await invoke("get_provider_default_key_cmd", { providerId });
        if (envKey) {
          apiKey = envKey;
        }
      } catch (e) {
        console.error("Failed to load default API key from system environment:", e);
      }
    }
    
    setPullingApiKey(apiKey);
    setPullingBaseUrl(baseUrl);
    setFetchedPullModels([]);
    setSelectedPullModels([]);
    setFilterQuery("");
    setIsPulling(false);
  };

  const handleFetchModelsForPullingProvider = async () => {
    if (!pullingProviderId) return;
    setIsPulling(true);
    try {
      let fetchUrl = pullingBaseUrl.trim();
      if (fetchUrl) {
        if (!fetchUrl.endsWith("/models") && !fetchUrl.endsWith("/models/")) {
          const cleanUrl = fetchUrl.replace(/\/$/, "");
          fetchUrl = `${cleanUrl}/models`;
        }
      }
      
      const existingModels = config.models?.providers?.[pullingProviderId]?.models || [];
      const existingModelIds = existingModels.map((m: any) => typeof m === "string" ? m : m.id);
      
      const list: string[] = await invoke("fetch_custom_endpoint_cmd", { 
        url: fetchUrl, 
        apiKey: pullingApiKey.trim() || null 
      });
      setFetchedPullModels(list);
      setSelectedPullModels(list.filter(m => existingModelIds.includes(m)));
    } catch (err) {
      console.error("Pull failed:", err);
      // 降级：如果拉取失败，尝试使用内置列表作为备选展示
      const builtin = providersList.find(p => p.id === pullingProviderId);
      const existingModels = config.models?.providers?.[pullingProviderId]?.models || [];
      const existingModelIds = existingModels.map((m: any) => typeof m === "string" ? m : m.id);
      
      if (builtin && builtin.default_models.length > 0) {
        setFetchedPullModels(builtin.default_models);
        setSelectedPullModels(builtin.default_models.filter(m => existingModelIds.includes(m)));
      } else {
        alert(lang === "zh" ? `连接拉取失败: ${err}` : `Fetch failed: ${err}`);
      }
    } finally {
      setIsPulling(false);
    }
  };

  const handlePullImportSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!pullingProviderId) return;

    const extraModels = extraModelsText
      .split(/[,\n]/)
      .map(x => x.trim())
      .filter(x => x.length > 0);
    
    const allModelsToImport = Array.from(new Set([...selectedPullModels, ...extraModels]));

    try {
      const updatedConfig = JSON.parse(JSON.stringify(config)) as OpenClawConfig;
      const provider = updatedConfig.models.providers[pullingProviderId] as ProviderConfig;
      if (provider) {
        provider.apiKey = pullingApiKey.trim() || undefined;
        provider.baseUrl = pullingBaseUrl.trim() || undefined;

        // 如果用户拉取并勾选了模型，将它们并入 models 中
        for (const m of allModelsToImport) {
          const exists = provider.models.some(x => x.id === m);
          if (!exists) {
            provider.models.push({
              id: m,
              name: m,
              contextWindow: undefined,
              maxTokens: undefined
            });
          }
        }
      }

      await invoke("save_config", { config: updatedConfig, metadata });
      setPullingProviderId(null);
      setExtraModelsText("");
      await loadConfig();
      setLogsList(prev => [
        ...prev, 
        `[SYSTEM] ${lang === "zh" ? `已成功保存 Provider [${pullingProviderId}] 配置！请执行热重启以应用更改。` : `Provider [${pullingProviderId}] config updated successfully! Please Hot-Restart to apply.`}`
      ]);
    } catch (err) {
      alert(`Save error: ${err}`);
    }
  };



  // Inline Parameter editing handler
  const handleUpdateModelParams = async (
    providerId: string,
    modelId: string,
    contextWindow?: number,
    maxTokens?: number
  ) => {
    const updatedConfig = JSON.parse(JSON.stringify(config));
    const provider = updatedConfig.models.providers[providerId];
    if (provider && Array.isArray(provider.models)) {
      const modelObj = provider.models.find((m: any) => m.id === modelId);
      if (modelObj) {
        modelObj.contextWindow = contextWindow !== undefined && !isNaN(contextWindow) ? contextWindow : null;
        modelObj.maxTokens = maxTokens !== undefined && !isNaN(maxTokens) ? maxTokens : null;
        
        try {
          await invoke("save_config", { config: updatedConfig, metadata });
          setConfig(updatedConfig);
          
          const logMsg = `[SYSTEM] ${t.paramsModified}`;
          setLogsList(prev => [...prev, logMsg]);
        } catch (err) {
          alert(`更新参数失败: ${err}`);
        }
      }
    }
  };

  // Clear Terminal logs
  const handleClearLogs = () => {
    setLogsList([]);
  };

  // Toggle Accordion Group collapsed/expanded status
  const toggleProviderAccordion = (provId: string) => {
    setCollapsedProviders(prev => ({
      ...prev,
      [provId]: prev[provId] !== undefined ? !prev[provId] : false
    }));
  };

  // Parse active models list from openclaw config (With parameter extraction)
  const activeModels: { 
    providerId: string; 
    modelId: string; 
    enabled: boolean; 
    key: string; 
    contextWindow?: number; 
    maxTokens?: number; 
  }[] = [];

  const providers = config.models?.providers || {};
  Object.keys(providers).forEach(providerId => {
    const providerObj = providers[providerId];
    if (providerObj && Array.isArray(providerObj.models)) {
      providerObj.models.forEach((modelObj: any) => {
        const modelId = typeof modelObj === "string" ? modelObj : modelObj.id;
        if (modelId) {
          const key = `${providerId}/${modelId}`;
          const isModelDisabled = metadata.disabled_models.includes(key);
          activeModels.push({
            providerId,
            modelId,
            enabled: !isModelDisabled,
            key,
            contextWindow: modelObj.contextWindow,
            maxTokens: modelObj.maxTokens
          });
        }
      });
    }
  });

  // Group active models by Provider ID
  const groupedModels: Record<string, typeof activeModels> = {};
  activeModels.forEach(m => {
    if (!groupedModels[m.providerId]) {
      groupedModels[m.providerId] = [];
    }
    groupedModels[m.providerId].push(m);
  });

  return (
    <div className="app-container">
      <div className="app-bg-glow"></div>
      
      {/* Header section with Global Agent Select tabs */}
      <header className="app-header">
        <div className="brand-section">
          <BrandLogo size={24} className="brand-icon text-indigo-400" />
          <h1 className="brand-title">Agent Model Manager</h1>
          <span className="brand-tag">{appVersion ? `v${appVersion}` : "v2.3.0"}</span>

          {/* 精美的 Segmented Control Agent 切换器 */}
          <div className="agent-segmented-control" style={{
            display: "flex",
            position: "relative",
            background: theme === "dark" ? "rgba(255, 255, 255, 0.02)" : "rgba(0, 0, 0, 0.03)",
            backdropFilter: "blur(12px)",
            WebkitBackdropFilter: "blur(12px)",
            border: "1px solid var(--border-glass)",
            borderRadius: "10px",
            padding: "2px",
            marginLeft: "16px",
            gap: "2px",
            boxShadow: theme === "dark" 
              ? "0 4px 15px rgba(0, 0, 0, 0.4), inset 0 1px 1px rgba(255, 255, 255, 0.05)"
              : "0 4px 15px rgba(0, 0, 0, 0.05), inset 0 1px 1px rgba(255, 255, 255, 0.8)",
            transition: "all 0.3s ease"
          }}>
            <button
              onClick={() => handleAgentSwitch("openclaw")}
              style={{
                background: currentAgent === "openclaw" 
                  ? (theme === "dark" ? "linear-gradient(135deg, rgba(139, 92, 246, 0.25) 0%, rgba(90, 24, 154, 0.3) 100%)" : "linear-gradient(135deg, rgba(139, 92, 246, 0.15) 0%, rgba(90, 24, 154, 0.1) 100%)")
                  : "transparent",
                border: currentAgent === "openclaw" 
                  ? (theme === "dark" ? "1px solid rgba(139, 92, 246, 0.4)" : "1px solid rgba(139, 92, 246, 0.3)")
                  : "1px solid transparent",
                outline: "none",
                borderRadius: "8px",
                color: currentAgent === "openclaw" ? "var(--text-primary)" : "var(--text-secondary)",
                fontFamily: "var(--font-sans)",
                fontSize: "0.78rem",
                fontWeight: 600,
                padding: "6px 14px",
                cursor: "pointer",
                display: "flex",
                alignItems: "center",
                gap: "5px",
                boxShadow: currentAgent === "openclaw"
                  ? "0 2px 8px rgba(139, 92, 246, 0.15)"
                  : "none",
                textShadow: currentAgent === "openclaw" && theme === "dark" ? "0 0 8px rgba(139, 92, 246, 0.5)" : "none",
                transition: "all 0.25s cubic-bezier(0.4, 0, 0.2, 1)"
              }}
            >
              <Layers size={12} style={{ color: currentAgent === "openclaw" ? "var(--primary)" : "inherit" }} />
              OpenClaw
            </button>
            <button
              onClick={() => handleAgentSwitch("hermes")}
              style={{
                background: currentAgent === "hermes"
                  ? (theme === "dark" ? "linear-gradient(135deg, rgba(6, 182, 212, 0.25) 0%, rgba(8, 145, 178, 0.3) 100%)" : "linear-gradient(135deg, rgba(6, 182, 212, 0.15) 0%, rgba(8, 145, 178, 0.1) 100%)")
                  : "transparent",
                border: currentAgent === "hermes"
                  ? (theme === "dark" ? "1px solid rgba(6, 182, 212, 0.4)" : "1px solid rgba(6, 182, 212, 0.3)")
                  : "1px solid transparent",
                outline: "none",
                borderRadius: "8px",
                color: currentAgent === "hermes" ? "var(--text-primary)" : "var(--text-secondary)",
                fontFamily: "var(--font-sans)",
                fontSize: "0.78rem",
                fontWeight: 600,
                padding: "6px 14px",
                cursor: "pointer",
                display: "flex",
                alignItems: "center",
                gap: "5px",
                boxShadow: currentAgent === "hermes"
                  ? "0 2px 8px rgba(6, 182, 212, 0.15)"
                  : "none",
                textShadow: currentAgent === "hermes" && theme === "dark" ? "0 0 8px rgba(6, 182, 212, 0.5)" : "none",
                transition: "all 0.25s cubic-bezier(0.4, 0, 0.2, 1)"
              }}
            >
              <Activity size={12} style={{ color: currentAgent === "hermes" ? "var(--secondary)" : "inherit" }} />
              Hermes
            </button>
          </div>
        </div>
        
        <div style={{ display: "flex", gap: "10px", alignItems: "center" }}>
          <button 
            className="btn btn-secondary btn-sm" 
            onClick={() => handleCheckUpdate(false)} 
            disabled={checkingUpdate}
            style={{ padding: "6px 8px" }}
            title={lang === "zh" ? "检测更新" : "Check for updates"}
          >
            <RefreshCw size={14} className={checkingUpdate ? "spinner" : ""} />
            <span style={{ marginLeft: "4px" }}>{lang === "zh" ? "检测更新" : "Updates"}</span>
          </button>

          <button className="btn btn-secondary btn-sm" onClick={toggleLang} style={{ padding: "6px 8px" }}>
            <Globe2 size={14} />
            <span style={{ marginLeft: "4px" }}>{lang === "zh" ? "EN" : "中"}</span>
          </button>

          <button className="btn btn-secondary btn-sm" onClick={toggleTheme} style={{ padding: "6px 8px" }}>
            {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
          </button>
        </div>
      </header>

      {/* Main Workspace (Conditional render by active Global Agent) */}
      {currentAgent === "pi" ? (
        <div className="glass-panel" style={{ flex: 1, justifyContent: "center" }}>
          <div className="under-development-box">
            <AlertTriangle size={52} color="var(--warning)" />
            <h2 style={{ fontSize: "1.5rem", fontWeight: 700, color: "var(--text-primary)" }}>
              {currentAgent.toUpperCase()} {t.underDev}
            </h2>
            <p style={{ maxWidth: "420px", fontSize: "0.95rem", color: "var(--text-secondary)" }}>
              {t.underDevDesc}
            </p>
          </div>
        </div>
      ) : (
        <div className="app-grid">
          
          {/* Panel 1: Daemon Process Control (Left, containing Gateway state badge) */}
          <section className="glass-panel">
            <div className="panel-header">
              <h2 className="panel-title">
                <Activity size={16} /> {t.daemonMgmt}
              </h2>
            </div>
            
            <div className="panel-body">
              {/* Executable missing warning banner */}
              {binaryPathNotFound && (
                <div className="pathway-warning-card">
                  <AlertTriangle size={16} style={{ marginBottom: "2px" }} />
                  <p>{t.pathwayGuide}</p>
                </div>
              )}

              <div className="status-card">
                {/* Gateway Daemon status badge moved inside panel */}
                <div className="status-row">
                  <span className="form-label" style={{ fontWeight: 650 }}>{t.daemonStatus}</span>
                  <div className={`status-badge ${isRunning ? 'running' : 'stopped'}`}>
                    <span className="status-dot"></span>
                    {isRunning ? t.daemonRunning : t.daemonStopped}
                  </div>
                </div>

                <div className="form-group" style={{ marginTop: "4px" }}>
                  <label className="form-label">{t.executablePath}</label>
                  <input 
                    type="text" 
                    className={`input-control ${binaryPathNotFound ? 'border-error' : ''}`}
                    value={binaryPath}
                    onChange={async (e) => {
                      const newPath = e.target.value;
                      setBinaryPath(newPath);
                      
                      // 动态检测路径可用性，即时更新找不到路径的引导警告
                      try {
                        const isPathValid: boolean = await invoke("validate_binary_path_cmd", { 
                          path: newPath 
                        });
                        setBinaryPathNotFound(!isPathValid);
                      } catch (validateErr) {
                        console.error("Path validation failed on input:", validateErr);
                        setBinaryPathNotFound(true);
                      }
                    }}
                    placeholder="e.g. openclaw"
                  />
                </div>
                
                <div style={{ display: "flex", flexDirection: "column", gap: "10px", marginTop: "6px" }}>
                  <button 
                    className="btn btn-primary btn-block" 
                    onClick={handleStartProcess} 
                    disabled={isRunning}
                  >
                    <Play size={14} /> {t.startGateway}
                  </button>
                  <button 
                    className="btn btn-danger btn-block" 
                    onClick={handleStopProcess} 
                    disabled={!isRunning}
                  >
                    <Square size={14} /> {t.stopGateway}
                  </button>
                  <button 
                    className="btn btn-secondary btn-block" 
                    onClick={handleHotRestart}
                  >
                    <RefreshCw size={14} /> {t.hotRestart}
                  </button>
                </div>
              </div>

              <div className="status-card" style={{ fontSize: "0.8rem" }}>
                <h4 style={{ fontWeight: 600, marginBottom: "4px" }}>{t.notice}</h4>
                <p style={{ color: "var(--text-secondary)", lineHeight: "1.4" }}>
                  {t.noticeText}
                </p>
              </div>
            </div>
          </section>

          {/* Panel 2: Center configurations and active models (Grouped by Provider) */}
          <section className="glass-panel" style={{ gap: "20px" }}>
            <div className="config-header-row">
              <h2 className="panel-title">
                <Settings size={16} /> {t.activeModels} ({activeModels.length})
              </h2>
              <button 
                className="btn btn-primary btn-sm"
                onClick={() => {
                  setModalTab("library");
                  setIsAddingModel(true);
                }}
              >
                <Plus size={14} /> {t.addModel}
              </button>
            </div>

            <div className="panel-body">
              {activeModels.length === 0 ? (
                <div style={{ display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", flex: 1, gap: "10px", color: "var(--text-muted)", padding: "40px 0" }}>
                  <AlertTriangle size={36} />
                  <p style={{ fontWeight: 550 }}>{t.emptyModels}</p>
                  <span style={{ fontSize: "0.8rem", textAlign: "center", maxWidth: "280px" }}>
                    {t.emptyModelsSub}
                  </span>
                  <div style={{ display: "flex", gap: "10px", marginTop: "10px" }}>
                    <button 
                      className="btn btn-primary btn-sm" 
                      onClick={() => {
                        setModalTab("library");
                        setIsAddingModel(true);
                      }}
                    >
                      {t.addModel}
                    </button>
                  </div>
                </div>
              ) : (
                <div className="active-models-list">
                  {Object.keys(groupedModels).sort((a, b) => a.localeCompare(b)).map(providerId => {
                    const isCollapsed = collapsedProviders[providerId] !== undefined ? collapsedProviders[providerId] : true;
                    const enabledCount = groupedModels[providerId].filter(m => m.enabled).length;
                    return (
                      <div className="provider-group-box" key={providerId}>
                        {/* Accordion Group Header - Clickable to fold */}
                        <div 
                          className="provider-group-header" 
                          onClick={() => toggleProviderAccordion(providerId)}
                          style={{ cursor: "pointer" }}
                        >
                          <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                            {isCollapsed ? <ChevronRight size={14} /> : <ChevronDown size={14} />}
                            <span>{providerId} ({enabledCount})</span>
                          </div>
                          <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
                            <span style={{ fontSize: "0.7rem", color: "var(--text-muted)", fontFamily: "var(--font-mono)", textTransform: "none" }}>
                              {providers[providerId]?.baseUrl || "Default Endpoint"}
                            </span>
                            <button 
                              className="btn btn-secondary btn-sm"
                              style={{ 
                                padding: "2px 6px", 
                                fontSize: "0.7rem", 
                                display: "flex", 
                                alignItems: "center", 
                                gap: "4px",
                                height: "20px",
                                background: "rgba(255,255,255,0.06)",
                                border: "1px solid var(--border-glass)",
                                borderRadius: "4px",
                                color: "var(--text-primary)"
                              }}
                              onClick={(e) => {
                                e.stopPropagation();
                                handlePullModelsForExistingProvider(providerId);
                              }}
                              title={lang === "zh" ? "编辑此 Provider 配置及拉取模型" : "Edit this Provider & Pull models"}
                            >
                              <Edit3 size={10} />
                              <span>{lang === "zh" ? "编辑" : "Edit"}</span>
                            </button>
                          </div>
                        </div>

                        {/* Group Body (Collapsible) */}
                        {!isCollapsed && (
          <div className="provider-group-body" style={{ padding: "0 10px 10px 10px" }}>
                            {[...groupedModels[providerId]].sort((a, b) => a.modelId.localeCompare(b.modelId)).map(({ modelId, enabled, key, contextWindow, maxTokens }) => {
                              const isDefault = config.agents.defaults.model.primary === key;
                              const latencyInfo = latencyMap[key];

                              return (
                                <div className={`model-card ${enabled ? '' : 'disabled'} ${isDefault ? 'active-primary' : ''}`} key={key} style={isDefault ? { border: "1px solid rgba(245, 158, 11, 0.45)", boxShadow: "0 0 12px rgba(245, 158, 11, 0.15)" } : {}}>
                                  <div className="model-card-header">
                                    <div className="model-name-box">
                                      <span className="model-name">{modelId}</span>
                                    </div>
                                    
                                    <div className="model-actions-right">
                                      {latencyInfo?.status === "loading" && (
                                        <span className="latency-badge loading">
                                          <RefreshCw size={12} className="spinner" /> {t.testing}
                                        </span>
                                      )}
                                      {latencyInfo?.status === "success" && (
                                        <span className="latency-badge success">
                                          {latencyInfo.latency} ms
                                        </span>
                                      )}
                                      {latencyInfo?.status === "error" && (
                                        <span className="latency-badge error" title={latencyInfo.errorMsg}>
                                          <ShieldAlert size={14} style={{ display: "inline", verticalAlign: "middle" }} /> {t.fail}
                                        </span>
                                      )}

                                      <button 
                                        className="btn btn-secondary btn-sm"
                                        style={{ padding: "4px 8px" }}
                                        onClick={() => validateModel(providerId, modelId)}
                                      >
                                        {t.test}
                                      </button>

                                      <label className="switch">
                                        <input 
                                          type="checkbox" 
                                          checked={enabled} 
                                          onChange={(e) => handleToggleModel(providerId, modelId, e.target.checked)}
                                        />
                                        <span className="slider"></span>
                                      </label>
                                      
                                      <button 
                                        className="btn btn-danger btn-sm"
                                        style={{ padding: "6px" }}
                                        onClick={() => setDeleteConfirmTarget({ providerId, modelId })}
                                      >
                                        <Trash2 size={12} />
                                      </button>
                                    </div>
                                  </div>

                                  {/* Editable parameters with Ctx dropdown select and maxTokens inputs */}
                                  <div className="model-param-row">
                                    <div className="param-input-box">
                                      <label>{t.contextLengthLabel}</label>
                                      <select
                                        style={{
                                          background: "rgba(0,0,0,0.15)",
                                          border: "1px solid var(--border-glass)",
                                          borderRadius: "6px",
                                          color: "var(--text-primary)",
                                          padding: "3px 6px",
                                          fontSize: "0.75rem",
                                          outline: "none"
                                        }}
                                        value={findClosestCtxValue(contextWindow)}
                                        onChange={(e) => handleUpdateModelParams(
                                          providerId,
                                          modelId,
                                          parseInt(e.target.value),
                                          maxTokens
                                        )}
                                      >
                                        {CTX_OPTIONS.map(opt => (
                                          <option 
                                            key={opt.value} 
                                            value={opt.value}
                                            style={{ backgroundColor: "var(--bg-app)", color: "var(--text-primary)" }}
                                          >
                                            {opt.label}
                                          </option>
                                        ))}
                                      </select>
                                    </div>
                                    <div className="param-input-box">
                                      <label>{t.maxTokensLabel}</label>
                                      <input 
                                        type="number" 
                                        placeholder="e.g. 4096"
                                        defaultValue={maxTokens || ""}
                                        onBlur={(e) => handleUpdateModelParams(
                                          providerId, 
                                          modelId, 
                                          contextWindow, 
                                          parseInt(e.target.value)
                                        )}
                                        onKeyDown={(e) => {
                                          if (e.key === "Enter") {
                                            (e.target as HTMLInputElement).blur();
                                          }
                                        }}
                                      />
                                    </div>
                                  </div>

                                  <div className="model-card-details" style={{ marginTop: "4px" }}>
                                    {isDefault ? (
                                      <span className="default-indicator" style={{ display: "inline-flex", alignItems: "center", gap: "4px", color: "#f59e0b", fontWeight: "600", fontSize: "0.8rem" }}>
                                        <Star size={12} fill="#f59e0b" style={{ color: "#f59e0b" }} /> {t.globalDefault}
                                      </span>
                                    ) : (
                                      enabled && (
                                        <span 
                                          className="default-btn-hint"
                                          onClick={() => handleSetDefault(key)}
                                          style={{ cursor: "pointer", display: "inline-flex", alignItems: "center", fontSize: "0.75rem", color: "var(--text-muted)" }}
                                        >
                                          {t.setDefault}
                                        </span>
                                      )
                                    )}
                                  </div>
                                </div>
                              );
                            })}
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          </section>

          {/* Panel 3: Gateway Output Logs Console (Right) */}
          <section className="glass-panel">
            <div className="panel-header">
              <h2 className="panel-title">
                <Terminal size={16} /> {t.gatewayLogs}
              </h2>
              <button 
                className="btn btn-secondary btn-sm"
                onClick={handleClearLogs}
                style={{ padding: "4px 8px" }}
              >
                {t.clearLogs}
              </button>
            </div>

            <div className="panel-body" style={{ padding: 0 }}>
              <div className="terminal-console">
                {/* 外部启动警告提示 */}
                {isRunning && logsList.length === 0 && (
                  <div style={{ color: "var(--warning)", fontSize: "0.72rem", padding: "10px", lineHeight: "1.4", background: "rgba(245,158,11,0.05)", borderRadius: "8px", border: "1px solid rgba(245,158,11,0.2)", marginBottom: "8px" }}>
                    <Info size={12} style={{ display: "inline", verticalAlign: "middle", marginRight: "4px" }} />
                    {t.sysLogsWarn}
                  </div>
                )}
                {logsList.length === 0 && !isRunning ? (
                  <div style={{ color: "var(--text-muted)", fontSize: "0.75rem", fontStyle: "italic", textAlign: "center", padding: "20px 0" }}>
                    {lang === "zh" ? "[当前暂无运行日志]" : "[No logs available]"}
                  </div>
                ) : (
                  logsList.map((log, index) => {
                    let logClass = "out";
                    if (log.startsWith("[SYSTEM]")) logClass = "sys";
                    else if (log.startsWith("[ERR]")) logClass = "err";

                    return (
                      <div className={`log-line ${logClass}`} key={index}>
                        {log}
                      </div>
                    );
                  })
                )}
                <div ref={terminalEndRef} />
              </div>
            </div>
          </section>

        </div>
      )}

      {/* ========================================================= */}
      {/* Unified Multi-Functional "Add Model" Popup Modal           */}
      {/* ========================================================= */}
      {isAddingModel && (
        <div className="modal-overlay">
          <div className="modal-content" style={{ width: "520px" }}>
            <div className="modal-header">
              <h3 className="modal-title">{t.addModelTitle}</h3>
              <span className="modal-close" onClick={() => setIsAddingModel(false)}>✕</span>
            </div>

            {/* Modal Internal Tabs */}
            <div className="modal-tab-row">
              <button 
                type="button"
                className={`modal-tab-btn ${modalTab === 'library' ? 'active' : ''}`}
                onClick={() => setModalTab("library")}
              >
                {t.officialCatalog}
              </button>
              <button 
                type="button"
                className={`modal-tab-btn ${modalTab === 'custom' ? 'active' : ''}`}
                onClick={() => setModalTab("custom")}
              >
                {t.customEndpoint}
              </button>
            </div>

            {/* Tab 1: Official Library Import */}
            {modalTab === "library" && (
              <form onSubmit={handleLibImportSubmit} style={{ display: "flex", flexDirection: "column", gap: "12px" }}>
                <div className="form-group">
                  <label className="form-label">{t.selectProvider}</label>
                  <div className="provider-select-list">
                    {providersList.map(prov => (
                      <div 
                        className={`provider-select-item ${selectedLibProvider?.id === prov.id ? 'selected' : ''}`}
                        key={String(prov.id)}
                        onClick={() => handleLibProviderClick(prov)}
                      >
                        {String(prov.name)}
                      </div>
                    ))}
                  </div>
                </div>

                <div className="form-group">
                  <label className="form-label">{t.apiKeyReq}</label>
                  <div style={{ display: "flex", gap: "8px" }}>
                    <input
                      type="password"
                      required
                      className="input-control"
                      style={{ flex: 1 }}
                      placeholder="API Key"
                      value={libApiKey}
                      onChange={e => setLibApiKey(e.target.value)}
                    />
                    <button
                      type="button"
                      className="btn btn-secondary btn-sm"
                      onClick={handleFetchLibModelsList}
                      disabled={isFetchingLib || !selectedLibProvider}
                    >
                      {isFetchingLib ? <RefreshCw size={12} className="spinner" /> : t.fetchModelsBtn}
                    </button>
                  </div>
                </div>

                <div className="form-group">
                  <label className="form-label">
                    {lang === "zh" ? "手动输入更多模型 ID (选填，支持逗号或换行分隔)" : "Manual Model IDs (Optional, comma or newline separated)"}
                  </label>
                  <textarea 
                    className="input-control" 
                    rows={2} 
                    placeholder="e.g. gpt-4-turbo, text-embedding-3" 
                    value={extraModelsText} 
                    onChange={e => setExtraModelsText(e.target.value)} 
                    style={{ resize: "vertical", minHeight: "48px" }}
                  />
                </div>

                <div className="form-group">
                  <label className="form-label">
                    勾选要添加的模型 ({selectedLibModels.length} / {fetchedLibModels.length})
                  </label>
                  {fetchedLibModels.length === 0 ? (
                    <div style={{ fontSize: "0.8rem", color: "var(--text-muted)", padding: "10px 0" }}>
                      {t.noModelsFetched}
                    </div>
                  ) : (
                    <>
                      <input 
                        type="text" 
                        className="input-control" 
                        style={{ marginBottom: "8px", fontSize: "0.75rem", padding: "4px 8px" }}
                        placeholder={lang === "zh" ? "🔍 输入关键字快速过滤列表..." : "🔍 Filter models list..."}
                        value={filterQuery}
                        onChange={e => setFilterQuery(e.target.value)}
                      />
                      <div style={{ display: "flex", gap: "10px", marginBottom: "4px" }}>
                        <button 
                          type="button" 
                          className="btn btn-secondary btn-sm"
                          style={{ padding: "2px 6px", fontSize: "0.7rem" }}
                          onClick={() => {
                            const visible = fetchedLibModels.filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()));
                            setSelectedLibModels(prev => Array.from(new Set([...prev, ...visible])));
                          }}
                        >
                          {t.selectAll}
                        </button>
                        <button 
                          type="button" 
                          className="btn btn-secondary btn-sm"
                          style={{ padding: "2px 6px", fontSize: "0.7rem" }}
                          onClick={() => {
                            const visible = fetchedLibModels.filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()));
                            setSelectedLibModels(prev => prev.filter(m => !visible.includes(m)));
                          }}
                        >
                          {t.deselectAll}
                        </button>
                      </div>
                      <div className="models-fetch-box">
                        {fetchedLibModels
                          .filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()))
                          .map(m => (
                            <label className="checkbox-row" key={m}>
                              <input 
                                type="checkbox" 
                                checked={selectedLibModels.includes(m)}
                                onChange={() => toggleLibraryModelSelection(m)}
                              />
                              <span>{m}</span>
                            </label>
                          ))}
                      </div>
                    </>
                  )}
                </div>

                <div className="modal-footer" style={{ marginTop: "8px" }}>
                  <button type="button" className="btn btn-secondary" onClick={() => setIsAddingModel(false)}>
                    {t.cancel}
                  </button>
                  <button type="submit" className="btn btn-primary" disabled={selectedLibModels.length === 0 && !extraModelsText.trim()}>
                    {t.confirmAdd}
                  </button>
                </div>
              </form>
            )}

            {/* Tab 2: Custom Endpoint Import */}
            {modalTab === "custom" && (
              <form onSubmit={handleCustomImportSubmit} style={{ display: "flex", flexDirection: "column", gap: "12px" }}>
                <div className="form-group">
                  <label className="form-label">{t.providerId}</label>
                  <input 
                    type="text" 
                    required
                    className="input-control" 
                    placeholder="e.g. openrouter"
                    value={customProviderId}
                    onChange={e => setCustomProviderId(e.target.value)}
                  />
                </div>

                <div className="form-group">
                  <label className="form-label">{t.apiKeyReq}</label>
                  <input 
                    type="password"
                    required
                    className="input-control" 
                    placeholder="API Key"
                    value={customApiKey}
                    onChange={e => setCustomApiKey(e.target.value)}
                  />
                </div>

                <div className="form-group">
                  <label className="form-label">
                    {lang === "zh" ? "API 协议类型 (api)" : "API Protocol Type (api)"}
                  </label>
                  <select 
                    className="input-control"
                    value={customApiType}
                    onChange={e => setCustomApiType(e.target.value)}
                    style={{
                      background: "rgba(0,0,0,0.15)",
                      border: "1px solid var(--border-glass)",
                      borderRadius: "6px",
                      color: "var(--text-primary)",
                      padding: "8px 12px",
                      outline: "none"
                    }}
                  >
                    <option value="openai-completions" style={{ backgroundColor: "var(--bg-app)", color: "var(--text-primary)" }}>openai-completions</option>
                    <option value="openai-responses" style={{ backgroundColor: "var(--bg-app)", color: "var(--text-primary)" }}>openai-responses</option>
                    <option value="anthropic-messages" style={{ backgroundColor: "var(--bg-app)", color: "var(--text-primary)" }}>anthropic-messages</option>
                  </select>
                </div>

                <div className="form-group">
                  <label className="form-label">{t.baseUrlReq}</label>
                  <div style={{ display: "flex", gap: "8px" }}>
                    <input 
                      type="url" 
                      required
                      className="input-control" 
                      style={{ flex: 1 }}
                      placeholder="e.g. https://openrouter.ai/api/v1"
                      value={customBaseUrl}
                      onChange={e => setCustomBaseUrl(e.target.value)}
                    />
                    <button 
                      type="button" 
                      className="btn btn-secondary btn-sm"
                      onClick={handleFetchCustomModelsList}
                      disabled={isFetchingCustom}
                    >
                      {isFetchingCustom ? <RefreshCw size={12} className="spinner" /> : t.fetchModelsBtn}
                    </button>
                  </div>
                </div>

                <div className="form-group">
                  <label className="form-label">
                    {lang === "zh" ? "手动输入更多模型 ID (选填，支持逗号或换行分隔)" : "Manual Model IDs (Optional, comma or newline separated)"}
                  </label>
                  <textarea 
                    className="input-control" 
                    rows={2} 
                    placeholder="e.g. customized-llama, my-fine-tuned-model" 
                    value={extraModelsText} 
                    onChange={e => setExtraModelsText(e.target.value)} 
                    style={{ resize: "vertical", minHeight: "48px" }}
                  />
                </div>

                <div className="form-group">
                  <label className="form-label">
                    勾选要添加的模型 ({selectedCustomModels.length} / {fetchedCustomModels.length})
                  </label>
                  {fetchedCustomModels.length === 0 ? (
                    <div style={{ fontSize: "0.8rem", color: "var(--text-muted)", padding: "10px 0" }}>
                      {t.noModelsFetched}
                    </div>
                  ) : (
                    <>
                      <input 
                        type="text" 
                        className="input-control" 
                        style={{ marginBottom: "8px", fontSize: "0.75rem", padding: "4px 8px" }}
                        placeholder={lang === "zh" ? "🔍 输入关键字快速过滤列表..." : "🔍 Filter models list..."}
                        value={filterQuery}
                        onChange={e => setFilterQuery(e.target.value)}
                      />
                      <div style={{ display: "flex", gap: "10px", marginBottom: "4px" }}>
                        <button 
                          type="button" 
                          className="btn btn-secondary btn-sm"
                          style={{ padding: "2px 6px", fontSize: "0.7rem" }}
                          onClick={() => {
                            const visible = fetchedCustomModels.filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()));
                            setSelectedCustomModels(prev => Array.from(new Set([...prev, ...visible])));
                          }}
                        >
                          {t.selectAll}
                        </button>
                        <button 
                          type="button" 
                          className="btn btn-secondary btn-sm"
                          style={{ padding: "2px 6px", fontSize: "0.7rem" }}
                          onClick={() => {
                            const visible = fetchedCustomModels.filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()));
                            setSelectedCustomModels(prev => prev.filter(m => !visible.includes(m)));
                          }}
                        >
                          {t.deselectAll}
                        </button>
                      </div>
                      <div className="models-fetch-box">
                        {fetchedCustomModels
                          .filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()))
                          .map(m => (
                            <label className="checkbox-row" key={m}>
                              <input 
                                type="checkbox" 
                                checked={selectedCustomModels.includes(m)}
                                onChange={() => toggleCustomModelSelection(m)}
                              />
                              <span>{m}</span>
                            </label>
                          ))}
                      </div>
                    </>
                  )}
                </div>

                <div className="modal-footer" style={{ marginTop: "8px" }}>
                  <button type="button" className="btn btn-secondary" onClick={() => setIsAddingModel(false)}>
                    {t.cancel}
                  </button>
                  <button type="submit" className="btn btn-primary" disabled={selectedCustomModels.length === 0 && !extraModelsText.trim()}>
                    {t.confirmAdd}
                  </button>
                </div>
              </form>
            )}



          </div>
        </div>
      )}

      {pullingProviderId && (
        <div className="modal-overlay">
          <div className="modal-content" style={{ width: "520px" }}>
            <div className="modal-header">
              <h3 className="modal-title">
                {lang === "zh" ? `编辑 Provider: ${pullingProviderId}` : `Edit Provider: ${pullingProviderId}`}
              </h3>
              <span className="modal-close" onClick={() => setPullingProviderId(null)}>✕</span>
            </div>

            <form onSubmit={handlePullImportSubmit} style={{ display: "flex", flexDirection: "column", gap: "12px", marginTop: "10px" }}>
              <div className="form-group">
                <label className="form-label">{t.apiKeyReq}</label>
                <input 
                  type="password" 
                  required
                  className="input-control" 
                  placeholder="API Key"
                  value={pullingApiKey}
                  onChange={e => setPullingApiKey(e.target.value)}
                />
              </div>

              <div className="form-group">
                <label className="form-label">
                  {pullingProviderId && OFFICIAL_BASE_URLS[pullingProviderId] ? t.baseUrl : t.baseUrlReq}
                </label>
                <input 
                  type="url" 
                  required={!(pullingProviderId && OFFICIAL_BASE_URLS[pullingProviderId])}
                  className="input-control" 
                  placeholder={pullingProviderId && OFFICIAL_BASE_URLS[pullingProviderId] ? "Base URL" : "Base URL (Required)"}
                  value={pullingBaseUrl}
                  onChange={e => setPullingBaseUrl(e.target.value)}
                />
              </div>

              <div className="form-group" style={{ display: "flex", justifyContent: "flex-end", marginTop: "-4px" }}>
                <button 
                  type="button" 
                  className="btn btn-secondary btn-sm" 
                  onClick={handleFetchModelsForPullingProvider}
                  disabled={isPulling}
                  style={{ display: "flex", alignItems: "center", gap: "6px", padding: "6px 12px" }}
                >
                  {isPulling ? <RefreshCw size={12} className="spinner" /> : <RefreshCw size={12} />}
                  <span>{lang === "zh" ? "连接并拉取最新模型列表" : "Connect & Fetch Models List"}</span>
                </button>
              </div>

              {/* 仅在正在拉取或已经拉取到模型时，才展开下面模型多选/手填区域 */}
              {(isPulling || fetchedPullModels.length > 0) && (
                <>
                  <div className="form-group">
                    <label className="form-label">
                      {lang === "zh" ? "手动输入更多模型 ID (选填，支持逗号或换行分隔)" : "Manual Model IDs (Optional, comma or newline separated)"}
                    </label>
                    <textarea 
                      className="input-control" 
                      rows={2} 
                      placeholder="e.g. gpt-4-turbo, customized-model" 
                      value={extraModelsText} 
                      onChange={e => setExtraModelsText(e.target.value)} 
                      style={{ resize: "vertical", minHeight: "48px" }}
                    />
                  </div>

                  <div className="form-group">
                    <label className="form-label">
                      {lang === "zh" ? "拉取到的候选模型列表" : "Fetched Available Models"} ({selectedPullModels.length} / {fetchedPullModels.length})
                    </label>

                    {isPulling ? (
                      <div style={{ display: "flex", alignItems: "center", justifyContent: "center", gap: "10px", padding: "20px 0", color: "var(--text-secondary)", fontSize: "0.85rem" }}>
                        <RefreshCw size={16} className="spinner" />
                        <span>{lang === "zh" ? "正在连接并拉取模型中..." : "Fetching models list..."}</span>
                      </div>
                    ) : (
                      <>
                        <input 
                          type="text" 
                          className="input-control" 
                          style={{ marginBottom: "8px", fontSize: "0.75rem", padding: "4px 8px" }}
                          placeholder={lang === "zh" ? "🔍 输入关键字快速过滤列表..." : "🔍 Filter models list..."}
                          value={filterQuery}
                          onChange={e => setFilterQuery(e.target.value)}
                        />
                        <div style={{ display: "flex", gap: "10px", marginBottom: "4px" }}>
                          <button 
                            type="button" 
                            className="btn btn-secondary btn-sm"
                            style={{ padding: "2px 6px", fontSize: "0.7rem" }}
                            onClick={() => {
                              const visible = fetchedPullModels.filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()));
                              setSelectedPullModels(prev => Array.from(new Set([...prev, ...visible])));
                            }}
                          >
                            {t.selectAll}
                          </button>
                          <button 
                            type="button" 
                            className="btn btn-secondary btn-sm"
                            style={{ padding: "2px 6px", fontSize: "0.7rem" }}
                            onClick={() => {
                              const visible = fetchedPullModels.filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()));
                              setSelectedPullModels(prev => prev.filter(m => !visible.includes(m)));
                            }}
                          >
                            {t.deselectAll}
                          </button>
                        </div>
                        <div className="models-fetch-box">
                          {fetchedPullModels
                            .filter(m => m.toLowerCase().includes(filterQuery.toLowerCase()))
                            .map(m => (
                              <label className="checkbox-row" key={m}>
                                <input 
                                  type="checkbox" 
                                  checked={selectedPullModels.includes(m)}
                                  onChange={() => {
                                    setSelectedPullModels(prev => 
                                      prev.includes(m) ? prev.filter(x => x !== m) : [...prev, m]
                                    );
                                  }}
                                />
                                <span>{m}</span>
                              </label>
                            ))}
                        </div>
                      </>
                    )}
                  </div>
                </>
              )}

              <div className="modal-footer" style={{ marginTop: "12px" }}>
                <button type="button" className="btn btn-secondary" onClick={() => setPullingProviderId(null)}>
                  {t.cancel}
                </button>
                <button 
                  type="submit" 
                  className="btn btn-primary" 
                >
                  {lang === "zh" ? "确认保存" : "Confirm Save"}
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* 升级提示弹窗 */}
      {showUpdateModal && updateInfo && (
        <div className="modal-overlay">
          <div className="modal-content" style={{ maxWidth: "500px" }}>
            <div className="modal-header">
              <h3>{lang === "zh" ? "发现新版本" : "New Version Available"}</h3>
              <span className="modal-close" onClick={() => setShowUpdateModal(false)}>✕</span>
            </div>
            <div className="modal-body">
              <div style={{ marginBottom: "16px" }}>
                <p><strong>{lang === "zh" ? "当前版本" : "Current Version"}:</strong> v{updateInfo.current_version}</p>
                <p><strong>{lang === "zh" ? "最新版本" : "Latest Version"}:</strong> <span style={{ color: "#38bdf8" }}>v{updateInfo.latest_version}</span></p>
              </div>
              
              {updateInfo.body && (
                <div style={{ marginBottom: "16px" }}>
                  <label>{lang === "zh" ? "更新日志" : "Changelog"}</label>
                  <pre style={{ 
                    background: "#0f172a", 
                    padding: "12px", 
                    borderRadius: "6px", 
                    maxHeight: "180px", 
                    overflowY: "auto", 
                    whiteSpace: "pre-wrap", 
                    fontSize: "0.85rem",
                    border: "1px solid #1e293b",
                    color: "#cbd5e1"
                  }}>
                    {updateInfo.body}
                  </pre>
                </div>
              )}
              
              {installingUpdate && (
                <p style={{ color: "#e2e8f0", fontSize: "0.9rem" }}>
                  ⏳ {lang === "zh" ? "正在下载并准备就地安装升级，应用即将自动重启..." : "Downloading and preparing installation, app will restart shortly..."}
                </p>
              )}
            </div>
            <div className="modal-footer">
              <button 
                type="button" 
                className="btn btn-secondary" 
                onClick={() => setShowUpdateModal(false)}
                disabled={installingUpdate}
              >
                {t.cancel}
              </button>
              <button 
                type="button" 
                className="btn btn-primary" 
                onClick={handleInstallUpdate}
                disabled={installingUpdate}
              >
                {installingUpdate ? (
                  lang === "zh" ? "正在升级..." : "Updating..."
                ) : (
                  !updateInfo.download_url ? (
                    lang === "zh" ? "去浏览器下载" : "Download in Browser"
                  ) : (
                    lang === "zh" ? "立即升级" : "Update Now"
                  )
                )}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Premium Glassmorphic Delete Confirmation Modal */}
      {deleteConfirmTarget && (
        <div className="modal-overlay" style={{ backdropFilter: "blur(12px)", zIndex: 1100 }}>
          <div className="modal-content" style={{ maxWidth: "420px", background: "rgba(15, 23, 42, 0.45)", border: "1px solid var(--border-glass)", boxShadow: "0 20px 40px rgba(0,0,0,0.5)" }}>
            <div className="modal-header">
              <h3 style={{ display: "flex", alignItems: "center", gap: "8px", color: "#f87171" }}>
                <ShieldAlert size={20} />
                {lang === "zh" ? "删除确认" : "Delete Confirmation"}
              </h3>
            </div>
            <div className="modal-body" style={{ padding: "20px 24px" }}>
              <p style={{ margin: 0, color: "var(--text-primary)", fontSize: "0.95rem", lineHeight: "1.6" }}>
                {lang === "zh" 
                  ? `确定要从配置中删除模型 ${deleteConfirmTarget.providerId}/${deleteConfirmTarget.modelId} 吗？`
                  : `Are you sure you want to permanently delete the model ${deleteConfirmTarget.providerId}/${deleteConfirmTarget.modelId} from your configuration?`
                }
              </p>
            </div>
            <div className="modal-footer" style={{ borderTop: "1px solid rgba(255, 255, 255, 0.05)", padding: "12px 24px" }}>
              <button 
                type="button" 
                className="btn btn-secondary" 
                onClick={() => setDeleteConfirmTarget(null)}
              >
                {lang === "zh" ? "取消" : "Cancel"}
              </button>
              <button 
                type="button" 
                className="btn btn-danger" 
                onClick={() => {
                  handleDeleteModel(deleteConfirmTarget.providerId, deleteConfirmTarget.modelId);
                  setDeleteConfirmTarget(null);
                }}
              >
                {lang === "zh" ? "确定删除" : "Delete"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
