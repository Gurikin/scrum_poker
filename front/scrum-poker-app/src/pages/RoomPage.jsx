import React, { useState, useEffect } from 'react';
import { useParams } from 'react-router-dom';
import { getRoom, submitEstimate, submitEstimateIsShown } from '../api/roomApi';
import GradeSelect from '../components/room/GradeSelect';
import ParticipantsList from '../components/room/ParticipantsList';
import CopyRoomLinkButton from '../components/room/CopyRoomLinkButton';
import RoomAccessModal from '../components/room/RoomAccessModal';
import EstimatesBoard from '../components/room/EstimatesBoard';

const RoomPage = () => {
  const { roomId } = useParams();
  const [roomData, setRoomData] = useState(null);
  const [userName, setUserName] = useState(''); // Добавляем состояние для имени
  const [selectedGrade, setSelectedGrade] = useState(null);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState(null);
  const [showAccessModal, setShowAccessModal] = useState(false);
  const [isCheckingAccess, setIsCheckingAccess] = useState(true);
  // ... существующие состояния
  const [showEstimates, setShowEstimates] = useState(false);

  useEffect(() => {
    const checkAccess = async () => {
      try {
        const data = await getRoom(roomId);
        setRoomData(data);

        // Проверяем, есть ли пользователь в комнате
        const storedName = localStorage.getItem('scrumPokerUserName');

        const isParticipant = data?.Ok?.participants.some(
          p => p.user_name === storedName
        );

        if (!isParticipant && !storedName) {
          setShowAccessModal(true);
        } else {
          setUserName(storedName);
        }
      } catch (err) {
        console.error('Error checking access:', err);
      } finally {
        setIsCheckingAccess(false);
      }
    };

    checkAccess();
  }, [roomId]);

  const handleJoinRoom = (name) => {
    localStorage.setItem('scrumPokerUserName', name);
    setUserName(name);
    setShowAccessModal(false);
    // Можно обновить данные комнаты
    getRoom(roomId).then(setRoomData);
  };

  useEffect(() => {
    const fetchRoomData = async () => {
      try {
        const data = await getRoom(roomId);
        setRoomData(data);
        setShowEstimates(data?.Ok?.estimates?.is_shown);

        // Получаем имя пользователя из localStorage или контекста
        const storedName = localStorage.getItem('scrumPokerUserName') || data?.Ok?.participants[0]?.user_name;
        setUserName(storedName);
      } catch (err) {
        setError('Failed to load room data');
      }
    };

    fetchRoomData();

    // Опционально: Подписка на обновления через WebSocket или polling
    const interval = setInterval(fetchRoomData, 5000);
    return () => clearInterval(interval);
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

  if (isCheckingAccess) {
    return <div className="loading-spinner">Loading...</div>;
  }

  // Функция для обновления состояния на сервере
  const toggleEstimatesVisibility = async () => {
    try {
      await submitEstimateIsShown(roomId, !showEstimates);
      setShowEstimates(!showEstimates);
    } catch (err) {
      console.error('Error updating estimates visibility:', err);
    }
  };

  return (
    <div className="mat-app-background">
      {showAccessModal ? (
        <RoomAccessModal
          roomId={roomId}
          onJoin={handleJoinRoom}
        />
      ) : (
        <div className="room-container">
          <div className="room-header">
            <h2>Room: {roomId}</h2>
            <CopyRoomLinkButton roomId={roomId} />
          </div>
          <button
            onClick={toggleEstimatesVisibility}
            className="toggle-visibility-button"
          >
            {showEstimates ? 'Hide Estimates' : 'Show Estimates'}
          </button>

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
      )}
      {roomData?.Ok?.estimates && (
        <EstimatesBoard
          estimates={roomData?.Ok?.estimates?.estimates || {}}
          currentUser={userName}
          isShown={showEstimates}
        />
      )}

      {!showEstimates && (
        <button
          onClick={() => setShowEstimates(true)}
          className="show-estimates-button"
        >
          Show All Estimates
        </button>
      )}
    </div>
  );
};

export default RoomPage;
