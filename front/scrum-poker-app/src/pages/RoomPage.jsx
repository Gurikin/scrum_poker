import React, { useState, useEffect } from 'react';
import { useParams } from 'react-router-dom';
import { getRoom, submitEstimate } from '../api/roomApi';
import GradeSelect from '../components/room/GradeSelect';
import ParticipantsList from '../components/room/ParticipantsList';
import CopyRoomLinkButton from '../components/room/CopyRoomLinkButton';

const RoomPage = () => {
  const { roomId } = useParams();
  const [roomData, setRoomData] = useState(null);
  const [userName, setUserName] = useState(''); // Добавляем состояние для имени
  const [selectedGrade, setSelectedGrade] = useState(null);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState(null);

  useEffect(() => {
    const fetchRoomData = async () => {
      try {
        const data = await getRoom(roomId);
        setRoomData(data);

        // Получаем имя пользователя из localStorage или контекста
        const storedName = localStorage.getItem('scrumPokerUserName') || data.participants[0]?.user_name;
        setUserName(storedName);
      } catch (err) {
        setError('Failed to load room data');
      }
    };

    fetchRoomData();
  }, [roomId]);

  const handleSubmitEstimate = async () => {
    if (!selectedGrade || !userName) return;

    setIsSubmitting(true);
    try {
      await submitEstimate(roomId, userName, selectedGrade);
      // Обновляем данные комнаты после отправки
      const updatedData = await getRoom(roomId);
      setRoomData(updatedData);
    } catch (err) {
      setError('Failed to submit estimate');
    } finally {
      setIsSubmitting(false);
    }
  };

  return (
    <div className="mat-app-background">
      <div className="room-container">
        <div className="room-header">
          <h2>Room: {roomId}</h2>
          <CopyRoomLinkButton roomId={roomId} />
        </div>

        {error && <div className="error-message">{error}</div>}

        <div className="user-info">
          <p>You are: <strong>{userName}</strong></p>
        </div>

        <GradeSelect
          grades={roomData?.Ok?.grade?.grade || []}
          selectedGrade={selectedGrade}
          onSelect={setSelectedGrade}
        />

        <button
          onClick={handleSubmitEstimate}
          disabled={!selectedGrade || isSubmitting}
        >
          {isSubmitting ? 'Submitting...' : 'Submit Estimate'}
        </button>

        <ParticipantsList
          participants={roomData?.Ok?.participants || []}
          estimates={roomData?.Ok?.estimates?.estimates || {}}
        />
      </div>
    </div>
  );
};

export default RoomPage;