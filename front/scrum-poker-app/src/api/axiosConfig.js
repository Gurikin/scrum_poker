import axios from 'axios';

const instance = axios.create({
  baseURL: process.env.REACT_APP_BACK_HOST_NAME,
  withCredentials: true, // Автоматически добавляет cookies ко всем запросам
  headers: {
    'Content-Type': 'application/json',
    'Accept': 'application/json'
  }
});

axios.interceptors.request.use(config => {
  console.log('Sending request to:', config.url);
  console.log('With credentials:', config.withCredentials);
  return config;
});

export default instance;