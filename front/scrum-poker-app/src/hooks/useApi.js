import { useState, useEffect, useCallback } from 'react';
import axios from 'axios';

export const useApi = () => {
  const [data, setData] = useState(null);
  const [error, setError] = useState(null);
  const [loading, setLoading] = useState(false);

  const fetchData = useCallback(async (url, method = 'GET', body = null) => {
    setLoading(true);
    try {
      const config = {
        method,
        url: `${process.env.REACT_APP_BACK_HOST_NAME}${url}`,
        data: body
      };
      const response = await axios(config);
      setData(response.data);
      setError(null);
      return response.data;
    } catch (err) {
      setError(err.response?.data || err.message);
      throw err;
    } finally {
      setLoading(false);
    }
  }, []);

  return { data, error, loading, fetchData };
};