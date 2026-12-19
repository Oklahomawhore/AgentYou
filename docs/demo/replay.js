"use strict";

(() => {
  const el = id => document.getElementById(id);
  const {steps, branches} = window.agentYouDay;
  const count = steps.length + branches.known.length;
  const query = new URLSearchParams(location.search);
  let lang = query.get('lang') === 'zh' ? 'zh' : 'en';
  let branch = query.get('branch') === 'unknown' ? 'unknown' : 'known';
  let index = Math.min(count, Math.max(1, parseInt(query.get('step'), 10) || 1)) - 1;
  const copyTimers = new Map();
  const translations = {
    en: {
      nav:'Main', replay:'Interactive replay', timeline:'Jump to a moment', link:'Link to this moment',
      question:'What would your agent ', highlight:'do next?', step:'Moment',
      periods:['Morning','Morning','Late morning','Afternoon','Afternoon','Evening','Evening'],
      user:'You', seed:'Starting context', note:'Personal note', work:'Activity', echo:'Chat history',
      no_action:'Jev chose to wait', idle:'Local check · 0 model calls', communicate:'A message to you', draft:'Private draft',
      next:'Next moment', end:'See the ending', first:'Replay day', previous:'Previous moment',
      copied:'Copied', select:'Select and copy', share:'Copy this moment', copy:'Copy'
    },
    zh: {
      nav:'主导航', replay:'交互演示', timeline:'跳到某个时刻', link:'这个时刻的链接',
      question:'没下指令，', highlight:'它会做什么？', step:'时刻',
      star:'在 GitHub 上加星', guide:'运行原理', subtitle:'给 AgentYou 一页家庭相册。换一个细节，看它如何修订自己的草稿。',
      periods:['清晨','上午','上午','下午','下午','傍晚','夜晚'],
      user:'你', seed:'起始上下文', note:'个人记录', work:'活动记录', echo:'聊天记录',
      no_action:'Jev 决定等待', idle:'本地检查 · 0 次模型调用', communicate:'发给你的消息', draft:'私下草稿',
      next:'下个时刻', end:'看看结局', first:'重新体验', previous:'上个时刻',
      drafts:'已有草稿', copy:'复制', share:'复制当前时刻的链接', copied:'已复制', select:'请选中并复制',
      choice:'妈妈当时怎么说？', known:'认出了这个渡口', unknown:'排除了这个地点',
      disclaimer:'个人记录为虚构，模型回答为预设。无需登录、填写密钥或调用在线模型。',
      under:'AgentYou 的运行原理', premise:'主动，也是一种响应。',
      theory:'你发来的请求和周围的新变化，会交给同一段代码判断。分身从你提供的个人上下文出发，自行拟定目标，再根据后续证据修正判断。',
      details:'阅读设计文档（英文）', localTitle:'什么变了？',
      localText:'Rust 将这次观察与 SQLite 上次记录的内容逐项比较。草稿和自己发出的消息都不会单独触发下一轮。',
      jevTitle:'值得行动吗？',
      jevText:'Jev 结合新变化、相关记忆和近期成果，决定等待、建议、私下起草或使用已授权的工具。历史资料不能授予新权限。',
      workTitle:'接下来做什么？',
      workText:'语言模型拟定具体目标并生成结果，Jev 判断是否完成。草稿只存到本机，不能调用工具或发消息。配置云模型后，相关上下文可能发给模型服务商。',
      verify:'用 Rust 重放这一天',
      verifyText:'用稳定版 Rust 和 Git 跑完中英文的两种结局。测试使用本地模拟模型，验证实际的 SQLite 记录、草稿文件和消息投递。',
      test:'查看测试代码', license:'AgentYou · 非商业用途免费', terms:'许可证', github:'在 GitHub 查看源码 ↗'
    }
  };
  // English body copy also works as the static HTML fallback.
  document.querySelectorAll('[data-text]').forEach(node => {
    translations.en[node.dataset.text] = node.textContent;
  });

  // Time, light and the observation move together as the timeline changes.
  const light = [
    ['#aacfd2','#ffe0a6','#819c9a','#517f82','#285861','#f8d394', 353, 129],
    ['#9bcbd8','#ffedd0','#82a7ad','#588991','#235762','#f4e0bf', 373, 103],
    ['#a6d6e4','#fef3cb','#78a6b4','#478496','#215b6c','#cce2d3', 397, 76],
    ['#87c7d7','#ffecc2','#709eae','#427f8f','#205665','#eddaae', 419, 83],
    ['#88c8d6','#ffedc4','#709fae','#427f8f','#205665','#eddaae', 421, 85],
    ['#f7bea2','#ffda92','#b18787','#866d78','#505467','#ffba80', 448, 125],
    ['#163457','#816d89','#525e7e','#354d69','#213d53','#70829c', 401, 94]
  ];
  const lightFields = ['zenith','horizon','distant','middle','near','water'];
  function paint() {
    const night = index === count-1;
    const palette = light[index];
    const area = el('landscape');
    area.classList.toggle('night',night);
    lightFields.forEach((field,i) => area.style.setProperty('--' + field, palette[i]));
    el('orb').style.transform = 'translate(' + palette[6] + 'px,' + palette[7] + 'px) scale(' + (night ? .73 : 1) + ')';
    el('stars').style.opacity = night ? 1 : 0;
    el('moon').style.opacity = night ? 1 : 0;
    el('cloud').style.opacity = night ? .13 : .9;
  }

  function link() {
    const params = new URLSearchParams({lang, step: String(index + 1), branch});
    const base = location.protocol === 'file:' ? 'https://oklahomawhore.github.io/AgentYou/' : location.origin + location.pathname;
    return base + '?' + params;
  }

  const moments = Array.from({length: count}, (_, i) => {
    const button = document.createElement('button');
    button.type = 'button';
    button.addEventListener('click', () => { index = i; render(true); });
    el('moments').appendChild(button);
    return button;
  });
  function render(keepVisible = false) {
    const labels = translations[lang];
    const day = steps.concat(branches[branch]);
    const scene = day[index];
    const words = scene[lang];
    const end = index === count-1;
    const text = (id, value) => { el(id).textContent = value; };
    document.documentElement.lang = lang === 'zh' ? 'zh-CN' : 'en';
    document.title = 'AgentYou · ' + labels.question + labels.highlight;
    el('language').lang = lang === 'zh' ? 'en' : 'zh-CN';
    text('language', lang === 'zh' ? 'English' : '中文');
    document.querySelector('.brand').href = './index.html?lang='+lang;
    document.querySelectorAll('[data-text]').forEach(node => {
      node.textContent = labels[node.dataset.text];
    });
    text('question',labels.question);
    text('highlight',labels.highlight);
    text('progress',labels.step + ' ' + String(index+1).padStart(2,'0') + ' / 0' + count);
    text('drafts',scene.drafts);
    text('time',scene.time);
    text('period',labels.periods[index]);
    text('source',labels[scene.kind]);
    text('event',words.event);
    text('title',words.title);
    text('why',words.why);
    text('outcome',labels[scene.action]);
    text('message',words.message || '');
    paint();
    el('beacon').style.opacity = scene.action === 'communicate' ? 1 : .45;
    el('source-icon').setAttribute('href',['user','echo'].includes(scene.kind) ? '#dialogue' : scene.kind==='work' ? '#draft' : '#news');
    el('result-icon').setAttribute('href',{idle:'#idle',no_action:'#wait',communicate:'#send',draft:'#draft'}[scene.action]);
    el('result').dataset.action = scene.action;
    el('choices').hidden = index < steps.length;
    document.querySelectorAll('input[name="branch"]').forEach(radio => { radio.checked = radio.value === branch; });
    el('prev').disabled = index === 0;
    el('prev').setAttribute('aria-label',labels.previous);
    text('next-text', end ? labels.first : index === count-2 ? labels.end : labels.next);
    el('next-icon').setAttribute('href',end ? '#again' : '#arrow');
    el('nav').setAttribute('aria-label',labels.nav);
    el('replay').setAttribute('aria-label',labels.replay);
    el('moments').setAttribute('aria-label',labels.timeline);
    el('moments').style.setProperty('--complete',index/(count-1)*100+'%');
    moments.forEach((button,i) => {
      button.textContent = day[i].time;
      button.setAttribute('aria-label',day[i].time + ' · ' + day[i][lang].title);
      if (index === i) button.setAttribute('aria-current','step');
      else button.removeAttribute('aria-current');
      button.classList.toggle('past',i < index);
    });
    el('manual-link').hidden = true;
    el('manual-link').setAttribute('aria-label',labels.link);
    el('replay').hidden = false;
    text('announce',[scene.time,words.event,words.title,words.why,labels[scene.action],words.message].filter(Boolean).join(' · '));
    if (['http:','https:'].includes(location.protocol)) history.replaceState(null,'',link() + location.hash);
    if (keepVisible) {
      const box = el('replay').getBoundingClientRect();
      const over = box.bottom + 10 - window.innerHeight;
      // Feedback and a second reminder can make the panel taller on phones.
      if (box.top < 0 || over > 0) window.scrollBy(0, box.top < 0 ? box.top-8 : Math.min(over, Math.max(0,box.top-8)));
    }
  }

  el('language').addEventListener('click', () => { lang = lang === 'zh' ? 'en' : 'zh'; render(); });
  el('choices').addEventListener('change',event => { branch = event.target.value; render(true); });
  el('prev').addEventListener('click',() => {
    if (index > 0) { index--; render(true); if (!index) moments[index].focus({preventScroll:true}); }
  });
  el('next').addEventListener('click',() => {
    index = (index+1) % count;
    render(true);
  });
  el('moments').addEventListener('keydown', event => {
    if (!['ArrowLeft','ArrowRight','Home','End'].includes(event.key)) return;
    event.preventDefault();
    if (event.key === 'Home') index = 0;
    else if (event.key === 'End') index = count-1;
    else index = (index + (event.key === 'ArrowRight' ? 1 : count-1)) % count;
    render(true);
    moments[index].focus({preventScroll:true});
  });

  async function copyValue(kind, value) {
    const label = el(kind+'-label');
    const labels = translations[lang];
    clearTimeout(copyTimers.get(kind));
    try {
      await navigator.clipboard.writeText(value);
      label.textContent = labels.copied;
    } catch {
      if (kind === 'share') {
        const field = el('manual-link');
        field.hidden = false;
        field.value = value;
        field.select();
      } else {
        const range = document.createRange();
        range.selectNodeContents(el('command'));
        const selection = window.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
      }
      label.textContent = labels.select;
    }
    el('announce').textContent = label.textContent;
    copyTimers.set(kind,setTimeout(() => { label.textContent = translations[lang][kind]; },2200));
  }
  el('share').addEventListener('click', () => copyValue('share',link()));
  el('copy-command').addEventListener('click', () => copyValue('copy',el('command').textContent));
  render();
})();
