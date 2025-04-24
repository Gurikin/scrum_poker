import instance from './axiosConfig';

const BASE_URL = process.env.REACT_APP_BACK_HOST_NAME;

export const greet = async () => {
  await instance.get(`${BASE_URL}/greet`);
};