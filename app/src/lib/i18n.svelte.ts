import { CH, LOCAL, LOGIN, type Channel, type InterfaceLanguage } from "./api";

let language = $state<InterfaceLanguage>("zh-CN");

export function setInterfaceLanguage(value: InterfaceLanguage) {
  language = value;
  document.documentElement.lang = value;
}

export function locale() {
  return language;
}

export function isTraditionalChinese() {
  return language === "zh-TW";
}

export function t(simplified: string, traditional: string) {
  return isTraditionalChinese() ? traditional : simplified;
}

const traditionalChannels = {
  doubao: { name: "豆包輸入法", short: "豆包", desc: "反應快，中英混說時辨識準確，適合日常輸入。", tags: ["線上", "串流", "推薦"] },
  wetype: { name: "微信輸入法", short: "微信", desc: "口語辨識穩定，會自動調整數字格式。", tags: ["線上", "串流"] },
  qwen: { name: "千問輸入法", short: "千問", desc: "千問輸入法官方雲端辨識，即時顯示中文文字。", tags: ["線上", "串流"] },
  baidu: { name: "百度輸入法", short: "百度", desc: "百度輸入法官方雲端辨識，即時顯示中文文字。", tags: ["線上", "串流"] },
  sogou: { name: "搜狗輸入法", short: "搜狗", desc: "搜狗輸入法官方雲端辨識，即時顯示中文文字。", tags: ["線上", "串流"] },
  iflytek: { name: "訊飛輸入法", short: "訊飛", desc: "訊飛輸入法官方雲端辨識，即時顯示中文文字。", tags: ["線上", "串流"] },
  chatterfly: { name: "Chatterfly", short: "Chatterfly", desc: "Chatterfly 官方雲端辨識，即時顯示中文文字。", tags: ["線上", "串流"] },
  qwenapp: { name: "千問 App", short: "千問 App", desc: "千問 App 官方雲端辨識，即時顯示中文文字，需登入千問帳號。", tags: ["線上", "串流", "需登入"] },
  bageshuo: { name: "叭哥說", short: "叭哥說", desc: "網易叭哥說官方雲端辨識，即時顯示中文文字，需登入有道帳號。", tags: ["線上", "串流", "需登入"] },
  offline: { name: "豆包離線", short: "豆包離線", desc: "豆包輸入法離線引擎，在本機執行，無網路時也可使用，音訊不會上傳。", tags: ["離線", "約 190 MB"] },
  wetypeoffline: { name: "微信離線", short: "微信離線", desc: "微信輸入法官方離線模型，在本機執行，無網路時也可使用，音訊不會上傳。", tags: ["離線", "約 100 MB"] },
  all: { name: "多服務辨識", short: "多服務辨識", desc: "勾選的服務會同時辨識並即時顯示候選文字。說完後，選一筆結果輸入到游標位置。", tags: ["平行辨識", "即時候選文字"] },
} satisfies Record<Channel, Omit<(typeof CH)[Channel], "logo">>;

export function channelInfo(channel: Channel) {
  return isTraditionalChinese() ? traditionalChannels[channel] : CH[channel];
}

export function localSize(channel: Channel) {
  const size = LOCAL[channel];
  return size && t(size, size.replace("约", "約").replace("MB", " MB"));
}

export function loginInfo(channel: Channel) {
  const info = LOGIN[channel];
  if (channel === "qwenapp" && isTraditionalChinese()) {
    return { account: "千問", cookie: "用瀏覽器登入 qianwen.com 後，從開發人員工具的 Cookie 複製 tongyi_sso_ticket 的值" };
  }
  if (channel === "bageshuo" && isTraditionalChinese()) {
    return { account: "有道", cookie: "用瀏覽器登入有道後，從開發人員工具的 Cookie 複製 DICT_PERS 的值" };
  }
  return info;
}

// These messages originate in the desktop backend. Keep error details and transcriptions intact.
const messages = new Map([
  ["没有可输入的位置，文字已复制到剪贴板", "找不到可輸入的位置，文字已複製到剪貼簿"],
  ["识别超时", "辨識逾時"],
  ["文字整理失败，已使用原文", "文字整理失敗，已使用原文"],
  ["未确认输入位置，文字已复制到剪贴板", "無法確認輸入位置，文字已複製到剪貼簿"],
  ["没有识别到内容", "沒有辨識到內容"],
  ["没有采集到音频", "沒有收到音訊"],
  ["千问没有识别文本", "千問沒有傳回辨識文字"],
  ["讯飞没有识别文本", "訊飛沒有傳回辨識文字"],
  ["离线模型未下载，已跳过", "離線模型尚未下載，已略過"],
  ["未登录，已跳过", "尚未登入，已略過"],
  ["候选补齐超时", "等待其餘候選文字逾時"],
  ["仅 1 路有效定稿 · 已省去 LLM", "只有 1 筆有效結果 · 已略過 LLM"],
  ["内置示例", "內建範例"],
  ["鼠标中键", "滑鼠中鍵"],
  ["鼠标侧键（后退）", "滑鼠側鍵（上一頁）"],
  ["鼠标侧键（前进）", "滑鼠側鍵（下一頁）"],
  ["离线模型未下载", "離線模型尚未下載"],
  ["语音包校验失败", "語音套件驗證失敗"],
  ["离线引擎异常退出", "離線引擎異常結束"],
  ["离线模型未就绪，请在设置中查看下载进度", "離線模型尚未就緒，請在設定中查看下載進度"],
  ["该渠道不需要登录", "這項辨識服務無須登入"],
  ["登录已失效", "登入已失效"],
  ["千问 App 登录已失效，请重新登录", "千問 App 登入已失效，請重新登入"],
  ["叭哥说登录已失效，请重新登录", "叭哥說登入已失效，請重新登入"],
  ["豆包设备注册 HTTP 失败", "豆包裝置註冊發生 HTTP 錯誤"],
  ["豆包设备注册被拒绝", "豆包裝置註冊遭拒"],
  ["微信密钥交换不完整", "微信金鑰交換未完成"],
  ["智能选择未开启", "智慧選擇尚未開啟"],
  ["请填写 API Key", "請填寫 API 金鑰"],
  ["没有可用的 key 行", "沒有可用的金鑰"],
  ["至少需要两条候选转写", "至少需要兩筆候選文字"],
  ["等待 Jev 超时", "等待 Jev 回應逾時"],
  ["OpenAI 未返回有效的候选选择", "OpenAI 未傳回有效的候選項目"],
  ["OpenAI 拒绝了本次选择", "OpenAI 拒絕這次選擇請求"],
  ["OpenAI choice 需要 2～255 条候选转写", "OpenAI choice 需要 2～255 筆候選文字"],
  ["OpenAI 响应不是有效 JSON", "OpenAI 回應的 JSON 格式無效"],
  ["请先填写 LLM API 地址（Base URL）", "請先填寫 LLM API 網址（Base URL）"],
  ["远程 LLM 地址必须使用 https://，http:// 只允许 localhost、127.0.0.1、::1", "遠端 LLM 網址須使用 https://，只有 localhost、127.0.0.1、::1 可使用 http://"],
  ["没有可用于融合的识别结果", "沒有可供整合的辨識結果"],
  ["LLM 返回了空内容", "LLM 傳回空白內容"],
  ["LLM 输出明显长于各渠道结果，已忽略", "LLM 輸出明顯長於各服務的辨識結果，已忽略"],
]);

const messagePrefixes = [
  ["鼠标按键 ", "滑鼠按鈕 "],
  ["识别失败：", "辨識失敗："],
  ["Jev 返回了无效序号 ", "Jev 傳回了無效的編號 "],
  ["下载失败 HTTP ", "下載失敗 HTTP "],
  ["离线引擎错误：", "離線引擎錯誤："],
  ["千问 App 连接失败：", "千問 App 連線失敗："],
  ["叭哥说连接失败：", "叭哥說連線失敗："],
  ["微信语音请求失败 ", "微信語音請求失敗 "],
  ["保存登录 Cookie 失败：", "儲存登入 Cookie 失敗："],
  ["响应不是 JSON：", "回應的 JSON 格式無效："],
  ["响应缺少 answers.pick.probabilities：", "回應缺少 answers.pick.probabilities："],
  ["LLM API 地址格式无效：", "LLM API 網址格式無效："],
  ["不支持的 LLM 地址协议：", "不支援的 LLM 網址協定："],
  ["LLM 请求失败：", "LLM 請求失敗："],
  ["LLM 响应解析失败：", "無法解析 LLM 回應："],
  ["LLM 流式读取失败：", "無法讀取 LLM 串流："],
] as const;

function traditionalMessage(message: string): string {
  const exact = messages.get(message);
  if (exact) return exact;
  for (const [from, to] of messagePrefixes) {
    if (message.startsWith(from)) return to + traditionalMessage(message.slice(from.length));
  }
  if (message.startsWith("已回退到 ")) {
    const name = message.slice("已回退到 ".length);
    const channel = (Object.keys(CH) as Channel[]).find((key) => CH[key].short === name || CH[key].name === name);
    return `已改用 ${channel ? traditionalChannels[channel].short : name}`;
  }
  if (message.startsWith("LLM 未配置：缺少")) {
    const details = message.slice("LLM 未配置：缺少".length).replace("地址", "網址").replace("API Key", "API 金鑰");
    return `LLM 尚未設定：缺少${details}`;
  }
  if (message.startsWith("没有找到 ")) return message.replace(/^没有找到 /, "找不到 ");
  const similarity = message.match(/^(\d+) 路一致 · 相似度 (\d+)% · 已省去 LLM$/);
  if (similarity) return `${similarity[1]} 筆結果一致 · 相似度 ${similarity[2]}% · 已略過 LLM`;
  if (message.endsWith("，已保留已识别的文字")) return traditionalMessage(message.slice(0, -"，已保留已识别的文字".length)) + "，已保留辨識出的文字";
  if (message.endsWith(" 校验失败")) return message.slice(0, -" 校验失败".length) + " 驗證失敗";
  return message;
}

export function uiMessage(message: string) {
  return isTraditionalChinese() ? traditionalMessage(message) : message;
}

export function shortcutName(name: string) {
  return isTraditionalChinese() ? name.split(" + ").map(traditionalMessage).join(" + ") : name;
}
